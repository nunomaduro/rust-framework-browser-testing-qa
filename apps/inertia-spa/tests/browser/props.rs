use crate::support::*;

#[laravel::test]
async fn local_state_survives_a_partial_reload(app: Application) {
    let page = app
        .visit("/")
        .await
        .press("Click me")
        .press("Click me")
        .assert_see_in("#clicks", "Clicked 2 times")
        .await;
    let before = page.text("#time").await;

    let page = page.press("Refresh time").assert_see_in("#clicks", "Clicked 2 times").await;
    page.assert_script(&format!("document.getElementById('time').textContent !== {before:?}"), true)
        .await;
}

#[laravel::test]
async fn a_partial_reload_keeps_the_other_props(app: Application) {
    app.visit("/")
        .await
        .press("Refresh time")
        .assert_see_in("#summary", "2 open, 1 done")
        .assert_see_in("#app-name", "Task board")
        .assert_path_is("/")
        .await;
}

#[laravel::test]
async fn a_full_reload_picks_up_new_data(app: Application) {
    let tasks = app.swap(app::Tasks::seeded());
    let page = mark(app.visit("/").await).await;
    tasks.all().iter_mut().for_each(|task| task.done = true);

    page.assert_see_in("#summary", "2 open, 1 done")
        .press("Reload everything")
        .assert_see_in("#summary", "0 open, 3 done")
        .assert_same_document()
        .await;
}

#[laravel::test]
async fn a_deferred_prop_shows_its_fallback_then_loads(app: Application) {
    app.visit("/tasks/1")
        .await
        .assert_see_in("#title", "Write the release notes")
        .assert_visible("#history-loading")
        .assert_see_in("#history", "Created “Write the release notes”")
        .assert_see_in("#history", "Viewed")
        .assert_not_present("#history-loading")
        .assert_count("#history li", 2)
        .await;
}

#[laravel::test]
async fn a_deferred_prop_loads_after_a_client_side_visit(app: Application) {
    let page = mark(app.visit("/tasks").await).await;

    page.click("Water the plants")
        .assert_see_in("#history", "Created “Water the plants”")
        .assert_see_in("#state", "Done")
        .assert_same_document()
        .await;
}

async fn shows_task(app: Application, id: usize, title: &str, priority: &str, state: &str) {
    app.visit(&format!("/tasks/{id}"))
        .await
        .assert_title(&format!("{title} - Tasks"))
        .assert_see_in("#priority", &format!("Priority: {priority}"))
        .assert_see_in("#state", state)
        .assert_see_in("#notes", "No notes")
        .await;
}

cases!(shows_task {
    the_first_task_page: (1, "Write the release notes", "high", "Open"),
    the_second_task_page: (2, "Review the pull request", "normal", "Open"),
    the_third_task_page: (3, "Water the plants", "low", "Done"),
});

#[laravel::test]
async fn shared_props_reach_every_page(app: Application) {
    app.visit("/about")
        .await
        .assert_see_in("#app-name", "Task board")
        .click("Tasks")
        .assert_see_in("#app-name", "Task board")
        .await;
}
