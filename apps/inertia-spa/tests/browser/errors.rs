use crate::support::*;

async fn not_found(app: Application, path: &str) {
    app.visit(path)
        .assert_see_in("#status", "404")
        .assert_title("Error 404 - Tasks")
        .assert_see_link("Back home")
        .await;
}

cases!(not_found {
    an_unknown_path_renders_the_error_component: ("/nope"),
    a_deep_unknown_path_renders_the_error_component: ("/a/b/c"),
    an_unknown_task_renders_the_error_component: ("/tasks/99"),
    a_task_id_that_is_not_a_number_renders_the_error_component: ("/tasks/first"),
    task_zero_renders_the_error_component: ("/tasks/0"),
    a_path_under_a_page_renders_the_error_component: ("/about/more"),
});

#[laravel::test]
async fn the_error_page_links_back_home(app: Application) {
    app.visit("/nope")
        .click("Back home")
        .assert_path_is("/")
        .assert_see("2 open, 1 done")
        .await;
}

#[laravel::test]
async fn a_client_side_visit_to_a_missing_task_shows_the_error_component(app: Application) {
    app.visit("/tasks")
        .execute("window.marker = 'kept'")
        .click("A missing task")
        .assert_see_in("#status", "404")
        .assert_path_is("/tasks/999")
        .assert_script("window.marker", "kept")
        .await;
}

#[laravel::test]
async fn pages_log_nothing_to_the_console(app: Application) {
    app.visit("/")
        .click("Tasks")
        .click("Water the plants")
        .assert_see_in("#history", "Viewed")
        .click("New task")
        .assert_no_console_logs()
        .assert_no_javascript_errors()
        .await;
}
