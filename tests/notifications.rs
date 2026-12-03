use laravel::{notification, testing::prelude::*};
use laravel_telegraph::{TelegraphChannel, TelegraphMessage, TelegraphRoute, TelegraphServiceProvider};

fn app() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(TelegraphServiceProvider::new());
        })
        .create()
}

#[laravel::test(app = app)]
async fn direct_routes_use_native_notification_fake(_app: Application) -> laravel::Result<()> {
    let fake = notification::fake();
    fake.assert_nothing_sent();
    let stored = TelegraphRoute::StoredChat { row_id: 42 };
    let direct = TelegraphRoute::DirectChat { bot_id: 1, chat_id: 42 };
    notification::to(&stored)
        .send(TelegraphMessage::new("immediate"))
        .await?;
    notification::to(&direct)
        .queue(TelegraphMessage::new("deferred"))
        .await?;
    fake.assert_sent_times::<TelegraphMessage>(2);
    fake.assert_sent_to_where::<TelegraphMessage>(&stored, |sent| {
        !sent.queued()
            && sent
                .message::<TelegraphChannel>()
                .is_some_and(|m| m.text == "immediate")
    });
    fake.assert_sent_to_where::<TelegraphMessage>(&direct, |sent| {
        sent.queued() && sent.notification().text == "deferred"
    });
    fake.assert_not_sent_to::<TelegraphMessage>(&TelegraphRoute::DirectChat { bot_id: 2, chat_id: 42 });
    Ok(())
}

#[laravel::test(app = app)]
async fn notification_fake_is_isolated(_app: Application) -> laravel::Result<()> {
    let fake = notification::fake();
    fake.assert_nothing_sent();
    let route = TelegraphRoute::StoredChat { row_id: 1 };
    notification::to(&route)
        .queue(TelegraphMessage::new("isolated"))
        .await?;
    fake.assert_sent_times::<TelegraphMessage>(1);
    Ok(())
}
