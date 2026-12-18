use crate::support::*;

#[laravel::test]
async fn the_first_visit_renders_the_page(app: Application) {
    app.visit("/")
        .await
        .assert_title("Home - Tasks")
        .assert_see("Task board")
        .assert_see_in("#app-name", "Task board")
        .assert_see_in("#summary", "2 open, 1 done")
        .assert_present("script[data-page]")
        .assert_no_javascript_errors()
        .assert_no_console_logs()
        .await;
}

/// A link loads the next page's JSON, not a new document.
async fn link_stays_in_the_document(app: Application, link: &str, path: &str, title: &str) {
    let page = mark(app.visit("/").await).await;

    page.click(link)
        .assert_path_is(path)
        .assert_title(title)
        .assert_same_document()
        .assert_visits(2)
        .await;
}

cases!(link_stays_in_the_document {
    the_tasks_link_is_a_client_side_visit: ("Tasks", "/tasks", "Tasks - Tasks"),
    the_new_task_link_is_a_client_side_visit: ("New task", "/tasks/create", "New task - Tasks"),
    the_about_link_is_a_client_side_visit: ("About", "/about", "About - Tasks"),
});

#[laravel::test]
async fn a_task_link_is_a_client_side_visit(app: Application) {
    let page = mark(app.visit("/tasks").await).await;

    page.click("Review the pull request")
        .assert_path_is("/tasks/2")
        .assert_see_in("#title", "Review the pull request")
        .assert_same_document()
        .await;
}

#[laravel::test]
async fn a_plain_link_loads_a_new_document(app: Application) {
    let page = mark(app.visit("/").await).await;

    page.click("Hard reload")
        .assert_path_is("/about")
        .assert_see("A task board built with Inertia and React.")
        .assert_new_document()
        .await;
}

#[laravel::test]
async fn an_inertia_location_response_reloads_the_document(app: Application) {
    let page = mark(app.visit("/tasks").await).await;

    page.navigate("/hard").assert_path_is("/about").assert_new_document().await;
}

#[laravel::test]
async fn many_visits_keep_one_document(app: Application) {
    let page = mark(app.visit("/").await).await;

    page.click("Tasks")
        .click("About")
        .click("New task")
        .click("Home")
        .click("Tasks")
        .assert_path_is("/tasks")
        .assert_same_document()
        .assert_visits(6)
        .await;
}

#[laravel::test]
async fn back_returns_to_the_previous_page(app: Application) {
    let page = mark(app.visit("/").await).await;

    page.click("Tasks")
        .assert_path_is("/tasks")
        .click("About")
        .assert_path_is("/about")
        .back()
        .assert_path_is("/tasks")
        .assert_see_in("#count", "3 tasks")
        .back()
        .assert_path_is("/")
        .assert_see("2 open, 1 done")
        .assert_same_document()
        .await;
}

#[laravel::test]
async fn forward_returns_to_the_next_page(app: Application) {
    let page = mark(app.visit("/").await).await;

    page.click("Tasks")
        .click("About")
        .back()
        .back()
        .forward()
        .assert_path_is("/tasks")
        .assert_title("Tasks - Tasks")
        .forward()
        .assert_path_is("/about")
        .assert_see("A task board built with Inertia and React.")
        .assert_same_document()
        .await;
}

/// Going back `steps` pages lands on the page visited that many links earlier.
async fn goes_back(app: Application, steps: usize, path: &str) {
    let mut page = app
        .visit("/")
        .await
        .click("Tasks")
        .click("New task")
        .click("About")
        .assert_path_is("/about")
        .await;
    for _ in 0..steps {
        page = page.back().await;
    }

    page.assert_path_is(path).await;
}

cases!(goes_back {
    back_once: (1, "/tasks/create"),
    back_twice: (2, "/tasks"),
    back_three_times: (3, "/"),
});

#[laravel::test]
async fn back_from_a_new_document_returns_to_the_spa(app: Application) {
    app.visit("/tasks")
        .await
        .click("Hard reload")
        .assert_path_is("/about")
        .back()
        .assert_path_is("/tasks")
        .assert_see_in("#count", "3 tasks")
        .await;
}

#[laravel::test]
async fn refreshing_a_client_side_url_loads_it_fresh(app: Application) {
    let page = mark(app.visit("/").await).await;

    page.click("About")
        .assert_same_document()
        .refresh()
        .assert_path_is("/about")
        .assert_see("A task board built with Inertia and React.")
        .assert_new_document()
        .assert_visits(1)
        .await;
}

#[laravel::test]
async fn navigate_loads_a_new_document(app: Application) {
    let page = mark(app.visit("/").await).await;

    page.navigate("/tasks").assert_see_in("#count", "3 tasks").assert_new_document().await;
}

#[laravel::test]
async fn hovering_a_prefetch_link_then_clicking_it(app: Application) {
    app.visit("/")
        .await
        .hover("About")
        .click("About")
        .assert_path_is("/about")
        .assert_see("A task board built with Inertia and React.")
        .await;
}

#[laravel::test]
async fn the_page_object_names_the_component(app: Application) {
    let page = app.visit("/tasks").await;
    let component = page.script("JSON.parse(document.querySelector('script[data-page]').textContent).component").await;

    assert_eq!(component, json!("Tasks/Index"));
}
