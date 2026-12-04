#!/usr/bin/env python3
"""Run the repository test suite (requires a checkout) with disposable PostgreSQL and Redis."""
import json
import os
import shutil
import socket
import subprocess
import sys
import tempfile
import time
from pathlib import Path


def run(*args, **kwargs):
    subprocess.run(args, check=True, **kwargs)


def framework_packages(metadata):
    """Reject multiple package identities for any resolved Laravel Rust component."""
    resolved = {node["id"] for node in metadata["resolve"]["nodes"]}
    family = {}
    for package in metadata["packages"]:
        name = package["name"]
        if package["id"] in resolved and (name == "laravel-rust" or name.startswith("laravel-rust-")):
            family.setdefault(name, []).append(package)
    for name in ("laravel-rust", "laravel-rust-core", "laravel-rust-queue"):
        if name not in family:
            raise ValueError(f"Missing resolved framework package: {name}")
    for name, packages in sorted(family.items()):
        if len(packages) != 1:
            raise ValueError(f"Split framework package {name}: " + ", ".join(p["id"] for p in packages))
        if not packages[0]["version"].startswith("0.2."):
            raise ValueError(f"Unexpected framework version: {packages[0]['id']}")
    return {name: packages[0]["id"] for name, packages in family.items()}


def check_framework_graph(manifest, env, cwd, host):
    metadata = subprocess.check_output(
        ["cargo", "metadata", "--locked", "--format-version", "1",
         "--filter-platform", host, "--manifest-path", str(manifest)],
        env=env, cwd=cwd,
    )
    try:
        return framework_packages(json.loads(metadata))
    except ValueError as error:
        raise SystemExit(f"{manifest}: {error}") from error


def free_port():
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        return sock.getsockname()[1]


def main():
    project = Path(__file__).resolve().parents[1]
    consumer = project / "tests/fixtures/consumer"
    if not all((consumer / name).is_file() for name in ("Cargo.toml", "Cargo.lock", "src/main.rs")):
        raise SystemExit(
            "The complete test gate requires a repository checkout with the consumer fixture. "
            "For a crates.io archive, run cargo test --locked instead."
        )

    # Laravel's for_testing() reads these files before applying explicit overrides.
    if any((project / name).exists() for name in (".env", ".env.testing")):
        raise SystemExit("Local gate requires a library checkout without .env or .env.testing.")

    for binary in ("initdb", "pg_ctl", "createdb", "redis-server", "cargo", "rustc"):
        if not shutil.which(binary):
            raise SystemExit(f"Missing required local executable: {binary}")

    port = free_port()
    redis_port = free_port()
    while redis_port == port:
        redis_port = free_port()
    env = os.environ.copy()
    # Do not let an inherited application database configuration select a real database.
    for key in list(env):
        if key.startswith(("DB_", "PG", "REDIS_", "QUEUE_", "SP_TEST_", "TELEGRAPH_TEST_")) or key in (
            "DATABASE_URL", "TELEGRAPH_TEST_DATABASE_URL"
        ):
            env.pop(key)
    env["DB_CONNECTION"] = "pgsql"
    env["QUEUE_CONNECTION"] = "database"

    host = next(line.removeprefix("host: ") for line in
                subprocess.check_output(["rustc", "-vV"], text=True, env=env).splitlines()
                if line.startswith("host: "))
    root_graph = check_framework_graph(project / "Cargo.toml", env, project, host)
    consumer_graph = check_framework_graph(consumer / "Cargo.toml", env, project, host)
    if any(root_graph.get(name) != package_id for name, package_id in consumer_graph.items()):
        raise SystemExit("Library and consumer resolve different Laravel Rust package identities.")
    print("Laravel Rust dependency graph check passed.", flush=True)

    # Compile a separate downstream crate against the published API contract.
    consumer_env = dict(env, CARGO_TARGET_DIR=str(project / "target" / "consumer"))
    run("cargo", "check", "--locked", "--manifest-path",
        str(consumer / "Cargo.toml"), env=consumer_env, cwd=project)

    with tempfile.TemporaryDirectory(prefix="telegraph-test-", dir="/tmp") as tmp:
        root = Path(tmp)
        data = root / "pg"
        redis_process = None
        try:
            run("initdb", "-D", str(data), "--username=telegraph_test",
                "--auth=trust", "--no-locale", "--encoding=UTF8",
                stdout=subprocess.DEVNULL, env=env)
            run("pg_ctl", "-D", str(data), "-l", str(root / "postgres.log"),
                "-o", f"-h 127.0.0.1 -p {port} -k {root}",
                "-w", "-t", "20", "start", stdout=subprocess.DEVNULL, env=env)
            redis_log = root / "redis.log"
            redis_process = subprocess.Popen(
                ["redis-server", "--bind", "127.0.0.1", "--port", str(redis_port),
                 "--save", "", "--appendonly", "no", "--dir", str(root),
                 "--logfile", str(redis_log), "--protected-mode", "yes"],
                stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, env=env)
            deadline = time.monotonic() + 15
            while time.monotonic() < deadline:
                if redis_process.poll() is not None:
                    raise SystemExit("Disposable Redis exited before startup.")
                if redis_log.is_file() and "Ready to accept connections" in redis_log.read_text():
                    break
                time.sleep(0.1)
            else:
                raise SystemExit("Disposable Redis did not become ready.")
            env["REDIS_URL"] = f"redis://127.0.0.1:{redis_port}"
            env["TELEGRAPH_TEST_REDIS_URL"] = env["REDIS_URL"]
            for database in ("telegraph_fresh", "telegraph_legacy", "telegraph_commands", "telegraph_legacy_redis"):
                run("createdb", "-h", "127.0.0.1", "-p", str(port),
                    "-U", "telegraph_test", database, env=env)
            # Even tests that do not require a database get only the disposable URL.
            env["DATABASE_URL"] = f"postgres://telegraph_test@127.0.0.1:{port}/telegraph_fresh"
            print("Disposable PostgreSQL and Redis started. Running local test suite.", flush=True)
            # Build the actual downstream binary, then smoke-test its CLI in an
            # empty directory so neither repository nor application .env is loaded.
            example_target = project / "target"
            example_build_env = dict(env, CARGO_TARGET_DIR=str(example_target))
            run("cargo", "build", "--locked", "--manifest-path", str(consumer / "Cargo.toml"),
                "--bin", "telegraph-example", env=example_build_env, cwd=project)
            example_dir = root / "example"
            example_dir.mkdir()
            example_env = {
                "PATH": env.get("PATH", os.defpath),
                "APP_ENV": "testing",
                "DB_CONNECTION": "pgsql",
                "DATABASE_URL": env["DATABASE_URL"],
                "QUEUE_CONNECTION": "database",
                "TELEGRAPH_BOT_ROW_ID": "1",
                "TELEGRAPH_WEBHOOK_SECRET": "example-fixture",
                "TELEGRAPH_INSTALL_MIGRATIONS": "false",
            }
            if os.name == "nt":
                example_env["SystemRoot"] = os.environ["SystemRoot"]
            binary = example_target / "debug" / ("telegraph-example.exe" if os.name == "nt" else "telegraph-example")
            listing = subprocess.run([str(binary), "list"], check=True, capture_output=True,
                                     text=True, timeout=30, cwd=example_dir, env=example_env)
            for name in ("telegraph:bot:create", "telegraph:chat:create", "telegraph:webhook:register",
                         "telegraph:webhook:unregister", "telegraph:webhook:info"):
                if name not in listing.stdout:
                    raise SystemExit(f"Consumer CLI missing command: {name}")
            print("Consumer CLI smoke test passed.", flush=True)
            run("cargo", "test", "--locked", "--all-targets", env=env, cwd=project)
            run("cargo", "test", "--locked", "--doc", env=env, cwd=project)
            for target, database, driver in (
                ("laravel", "telegraph_fresh", "database"),
                ("sp_compat", "telegraph_legacy", "database"),
                ("commands", "telegraph_commands", "database"),
                ("sp_compat", "telegraph_legacy_redis", "redis"),
            ):
                env["TELEGRAPH_TEST_QUEUE_DRIVER"] = driver
                url = f"postgres://telegraph_test@127.0.0.1:{port}/{database}"
                env["TELEGRAPH_TEST_DATABASE_URL"] = url
                env["DATABASE_URL"] = url
                run("cargo", "test", "--locked", "--test", target, "--", "--ignored", "--test-threads=1", env=env, cwd=project)
        finally:
            if redis_process is not None and redis_process.poll() is None:
                redis_process.terminate()
                try:
                    redis_process.wait(timeout=10)
                except subprocess.TimeoutExpired:
                    redis_process.kill()
                    redis_process.wait()
            if (data / "postmaster.pid").exists():
                run("pg_ctl", "-D", str(data), "-m", "fast", "-w", "stop",
                    stdout=subprocess.DEVNULL, env=env)


if __name__ == "__main__":
    try:
        main()
    except subprocess.CalledProcessError as error:
        sys.exit(error.returncode)
