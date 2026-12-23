use crate::support::*;

#[laravel::test]
async fn the_first_visit_renders_the_page(app: Application) {
    app.visit("/")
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
    app.visit("/")
        .execute("window.marker = 'kept'")
        .click(link)
        .assert_path_is(path)
        .assert_title(title)
        .assert_script("window.marker", "kept")
        .assert_script("window.inertiaVisits", 2)
        .await;
}

cases!(link_stays_in_the_document {
    the_tasks_link_is_a_client_side_visit: ("Tasks", "/tasks", "Tasks - Tasks"),
    the_new_task_link_is_a_client_side_visit: ("New task", "/tasks/create", "New task - Tasks"),
    the_about_link_is_a_client_side_visit: ("About", "/about", "About - Tasks"),
});

#[laravel::test]
async fn a_task_link_is_a_client_side_visit(app: Application) {
    app.visit("/tasks")
        .execute("window.marker = 'kept'")
        .click("Review the pull request")
        .assert_path_is("/tasks/2")
        .assert_see_in("#title", "Review the pull request")
        .assert_script("window.marker", "kept")
        .await;
}

#[laravel::test]
async fn a_plain_link_loads_a_new_document(app: Application) {
    app.visit("/")
        .execute("window.marker = 'kept'")
        .click("Hard reload")
        .assert_path_is("/about")
        .assert_see("A task board built with Inertia and React.")
        .assert_script("typeof window.marker", "undefined")
        .await;
}

#[laravel::test]
async fn an_inertia_location_response_reloads_the_document(app: Application) {
    app.visit("/tasks")
        .execute("window.marker = 'kept'")
        .navigate("/hard")
        .assert_path_is("/about")
        .assert_script("typeof window.marker", "undefined")
        .await;
}

#[laravel::test]
async fn many_visits_keep_one_document(app: Application) {
    app.visit("/")
        .execute("window.marker = 'kept'")
        .click("Tasks")
        .click("About")
        .click("New task")
        .click("Home")
        .click("Tasks")
        .assert_path_is("/tasks")
        .assert_script("window.marker", "kept")
        .assert_script("window.inertiaVisits", 6)
        .await;
}

#[laravel::test]
async fn back_returns_to_the_previous_page(app: Application) {
    app.visit("/")
        .execute("window.marker = 'kept'")
        .click("Tasks")
        .assert_path_is("/tasks")
        .click("About")
        .assert_path_is("/about")
        .back()
        .assert_path_is("/tasks")
        .assert_see_in("#count", "3 tasks")
        .back()
        .assert_path_is("/")
        .assert_see("2 open, 1 done")
        .assert_script("window.marker", "kept")
        .await;
}

#[laravel::test]
async fn forward_returns_to_the_next_page(app: Application) {
    app.visit("/")
        .execute("window.marker = 'kept'")
        .click("Tasks")
        .assert_path_is("/tasks")
        .click("About")
        .assert_path_is("/about")
        .back()
        .back()
        .forward()
        .assert_path_is("/tasks")
        .assert_title("Tasks - Tasks")
        .forward()
        .assert_path_is("/about")
        .assert_see("A task board built with Inertia and React.")
        .assert_script("window.marker", "kept")
        .await;
}

/// Going back `steps` pages lands on the page visited that many links earlier.
async fn goes_back(app: Application, steps: usize, path: &str) {
    let page = app.visit("/")
        .click("Tasks")
        .assert_path_is("/tasks")
        .click("New task")
        .assert_path_is("/tasks/create")
        .click("About")
        .assert_path_is("/about")
        .await;
    for _ in 0..steps {
        page.back().await;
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
        .click("Hard reload")
        .assert_path_is("/about")
        .back()
        .assert_path_is("/tasks")
        .assert_see_in("#count", "3 tasks")
        .await;
}

#[laravel::test]
async fn refreshing_a_client_side_url_loads_it_fresh(app: Application) {
    app.visit("/")
        .execute("window.marker = 'kept'")
        .click("About")
        .assert_path_is("/about")
        .assert_script("window.marker", "kept")
        .refresh()
        .assert_path_is("/about")
        .assert_see("A task board built with Inertia and React.")
        .assert_script("typeof window.marker", "undefined")
        .assert_script("window.inertiaVisits", 1)
        .await;
}

#[laravel::test]
async fn navigate_loads_a_new_document(app: Application) {
    app.visit("/")
        .execute("window.marker = 'kept'")
        .navigate("/tasks")
        .assert_see_in("#count", "3 tasks")
        .assert_script("typeof window.marker", "undefined")
        .await;
}

#[laravel::test]
async fn hovering_a_prefetch_link_then_clicking_it(app: Application) {
    app.visit("/")
        .hover("About")
        .click("About")
        .assert_path_is("/about")
        .assert_see("A task board built with Inertia and React.")
        .await;
}

#[laravel::test]
async fn the_page_object_names_the_component(app: Application) {
    let page = app.visit("/tasks").await;
    let component: String = page.script("JSON.parse(document.querySelector('script[data-page]').textContent).component").await;

    assert_eq!(component, "Tasks/Index");
}
