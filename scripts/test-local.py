#!/usr/bin/env python3
"""Run the repository test suite (requires a checkout) with disposable PostgreSQL."""
import os
import shutil
import socket
import subprocess
import sys
import tempfile
from pathlib import Path


def run(*args, **kwargs):
    subprocess.run(args, check=True, **kwargs)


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

    for binary in ("initdb", "pg_ctl", "createdb", "cargo"):
        if not shutil.which(binary):
            raise SystemExit(f"Missing required local executable: {binary}")

    port = free_port()
    env = os.environ.copy()
    # Do not let an inherited application database configuration select a real database.
    for key in list(env):
        if key.startswith(("DB_", "PG", "REDIS_", "QUEUE_", "SP_TEST_")) or key in (
            "DATABASE_URL", "TELEGRAPH_TEST_DATABASE_URL"
        ):
            env.pop(key)
    env["DB_CONNECTION"] = "pgsql"
    env["QUEUE_CONNECTION"] = "database"

    # Compile a separate downstream crate against the published API contract.
    consumer_env = dict(env, CARGO_TARGET_DIR=str(project / "target" / "consumer"))
    run("cargo", "check", "--locked", "--manifest-path",
        str(consumer / "Cargo.toml"), env=consumer_env, cwd=project)

    with tempfile.TemporaryDirectory(prefix="telegraph-test-", dir="/tmp") as tmp:
        root = Path(tmp)
        data = root / "pg"
        try:
            run("initdb", "-D", str(data), "--username=telegraph_test",
                "--auth=trust", "--no-locale", "--encoding=UTF8",
                stdout=subprocess.DEVNULL, env=env)
            run("pg_ctl", "-D", str(data), "-l", str(root / "postgres.log"),
                "-o", f"-h 127.0.0.1 -p {port} -k {root}",
                "-w", "-t", "20", "start", stdout=subprocess.DEVNULL, env=env)
            for database in ("telegraph_fresh", "telegraph_legacy"):
                run("createdb", "-h", "127.0.0.1", "-p", str(port),
                    "-U", "telegraph_test", database, env=env)
            # Even tests that do not require a database get only the disposable URL.
            env["DATABASE_URL"] = f"postgres://telegraph_test@127.0.0.1:{port}/telegraph_fresh"
            print("Disposable PostgreSQL started. Running local test suite.", flush=True)
            run("cargo", "test", "--locked", "--all-targets", env=env, cwd=project)
            for target, database in (("laravel", "telegraph_fresh"), ("sp_compat", "telegraph_legacy")):
                url = f"postgres://telegraph_test@127.0.0.1:{port}/{database}"
                env["TELEGRAPH_TEST_DATABASE_URL"] = url
                env["DATABASE_URL"] = url
                run("cargo", "test", "--locked", "--test", target, "--", "--ignored", "--test-threads=1", env=env, cwd=project)
        finally:
            if (data / "postmaster.pid").exists():
                run("pg_ctl", "-D", str(data), "-m", "fast", "-w", "stop",
                    stdout=subprocess.DEVNULL, env=env)


if __name__ == "__main__":
    try:
        main()
    except subprocess.CalledProcessError as error:
        sys.exit(error.returncode)
