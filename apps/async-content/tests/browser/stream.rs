use crate::support::*;

/// Each event of the stream lands on the page, in order, then the stream finishes.
async fn receives(app: Application, count: usize) {
    let page = app
        .visit(&format!("/stream?count={count}"))
        .await
        .assert_see_in("#state", "Finished")
        .assert_count("#updates li", count)
        .assert_see_in("#count", &count.to_string());
    if count > 0 {
        page.assert_see_in("#updates li:first-child", "Update 1")
            .assert_see_in("#updates li:last-child", &format!("Update {count}"))
            .await;
    } else {
        page.await;
    }
}

cases!(receives {
    no_events: (0),
    one_event: (1),
    two_events: (2),
    three_events: (3),
    four_events: (4),
    five_events: (5),
    six_events: (6),
    seven_events: (7),
    eight_events: (8),
    ten_events: (10),
    twelve_events: (12),
    fifteen_events: (15),
    twenty_events: (20),
});

#[laravel::test]
async fn the_stream_sends_five_by_default(app: Application) {
    app.visit("/stream").await.assert_see_in("#state", "Finished").assert_count("#updates li", 5).await;
}

#[laravel::test]
async fn the_stream_is_capped_at_twenty(app: Application) {
    app.visit("/stream?count=99").await.assert_see_in("#state", "Finished").assert_count("#updates li", 20).await;
}

#[laravel::test]
async fn updates_arrive_one_at_a_time(app: Application) {
    app.visit("/stream?count=20")
        .await
        .assert_see_in("#state", "Live")
        .assert_present("#updates li[data-n='3']")
        .assert_not_present("#updates li[data-n='20']")
        .assert_present("#updates li[data-n='20']")
        .await;
}

#[laravel::test]
async fn a_refresh_restarts_the_stream(app: Application) {
    app.visit("/stream?count=3")
        .await
        .assert_see_in("#state", "Finished")
        .refresh()
        .assert_see_in("#state", "Finished")
        .assert_count("#updates li", 3)
        .await;
}
