use crate::support::*;

#[laravel::test]
async fn each_test_starts_with_empty_storage(app: Application) {
    app.visit("/todos")
        .assert_count("#todos li", 0)
        .assert_see("0 items left")
        .assert_script("localStorage.length", 0)
        .await;
}

/// Added todos show in order, and count as left.
async fn adds(app: Application, todos: &[&str]) {
    let page = app.visit("/todos").await;
    for todo in todos {
        page.fill("new-todo", todo).press("Add").await;
    }

    page.assert_count("#todos li", todos.len())
        .assert_see(&format!("{} items left", todos.len()))
        .assert_value("new-todo", "")
        .await;
    for (index, todo) in todos.iter().enumerate() {
        page.assert_see_in(&format!("@todo-{index}"), todo).await;
    }
}

cases!(adds {
    adding_one_todo: (&["Buy milk"]),
    adding_two_todos: (&["Buy milk", "Walk the dog"]),
    adding_four_todos: (&["One", "Two", "Three", "Four"]),
    adding_a_todo_with_markup_shows_it_as_text: (&["<b>bold</b>"]),
    adding_a_unicode_todo: (&["Café ☕ 東京"]),
});

#[laravel::test]
async fn a_blank_todo_is_not_added(app: Application) {
    app.visit("/todos").fill("new-todo", "   ").press("Add").assert_count("#todos li", 0).await;
}

#[laravel::test]
async fn pressing_enter_adds_a_todo(app: Application) {
    app.visit("/todos")
        .type_in_slowly("new-todo", "Typed\n")
        .assert_see_in("#todos", "Typed")
        .assert_path_is("/todos")
        .await;
}

#[laravel::test]
async fn checking_a_todo_completes_it(app: Application) {
    app.visit("/todos")
        .fill("new-todo", "First")
        .press("Add")
        .fill("new-todo", "Second")
        .press("Add")
        .check("#todo-0")
        .assert_checked("#todo-0")
        .assert_present("li.done[data-test=todo-0]")
        .assert_see("1 items left")
        .await;
}

#[laravel::test]
async fn clicking_the_label_completes_it(app: Application) {
    app.visit("/todos")
        .fill("new-todo", "By label")
        .press("Add")
        .click("By label")
        .assert_checked("#todo-0")
        .assert_see("0 items left")
        .await;
}

#[laravel::test]
async fn todos_survive_a_reload(app: Application) {
    app.visit("/todos")
        .fill("new-todo", "Keep")
        .press("Add")
        .fill("new-todo", "Also keep")
        .press("Add")
        .check("#todo-1")
        .refresh()
        .assert_count("#todos li", 2)
        .assert_checked("#todo-1")
        .assert_not_checked("#todo-0")
        .assert_see("1 items left")
        .await;
}

#[laravel::test]
async fn todos_survive_leaving_and_coming_back(app: Application) {
    app.visit("/todos")
        .fill("new-todo", "Persistent")
        .press("Add")
        .click("Counter")
        .assert_path_is("/counter")
        .click("Todos")
        .assert_see_in("#todos", "Persistent")
        .await;
}

#[laravel::test]
async fn todos_are_stored_as_json(app: Application) {
    #[derive(serde::Deserialize, Debug, PartialEq)]
    #[serde(deny_unknown_fields)]
    struct Todo {
        text: String,
        done: bool,
    }

    let page = app.visit("/todos")
        .fill("new-todo", "Stored")
        .press("Add")
        .await;
    let stored: Vec<Todo> = page.script("JSON.parse(localStorage.getItem('todos'))").await;

    assert_eq!(stored, [Todo { text: "Stored".to_owned(), done: false }]);
}

#[laravel::test]
async fn storage_set_by_a_script_shows_after_a_reload(app: Application) {
    app.visit("/todos")
        .execute(r#"localStorage.setItem('todos', JSON.stringify([{ text: "Seeded", done: true }]))"#)
        .refresh()
        .assert_see_in("#todos", "Seeded")
        .assert_checked("#todo-0")
        .await;
}

#[laravel::test]
async fn removing_a_todo(app: Application) {
    app.visit("/todos")
        .fill("new-todo", "A")
        .press("Add")
        .fill("new-todo", "B")
        .press("Add")
        .fill("new-todo", "C")
        .press("Add")
        .click("[aria-label='Remove 1']")
        .assert_count("#todos li", 2)
        .assert_dont_see_in("#todos", "B")
        .assert_see_in("@todo-1", "C")
        .await;
}

#[laravel::test]
async fn clearing_completed_keeps_the_rest(app: Application) {
    app.visit("/todos")
        .fill("new-todo", "A")
        .press("Add")
        .fill("new-todo", "B")
        .press("Add")
        .fill("new-todo", "C")
        .press("Add")
        .check("#todo-0")
        .check("#todo-2")
        .press("Clear completed")
        .assert_count("#todos li", 1)
        .assert_see_in("#todos", "B")
        .assert_see("1 items left")
        .await;
}
