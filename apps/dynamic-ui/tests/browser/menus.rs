use crate::support::*;

#[laravel::test]
async fn the_menu_items_are_hidden_until_hover(app: Application) {
    app.visit("/menus")
        .await
        .assert_missing("#menu-new")
        .hover("#file")
        .assert_visible("#menu-new")
        .assert_visible("#menu-open")
        .await;
}

/// A CSS hover menu stays open while the mouse moves onto its item.
async fn picks_menu_item(app: Application, item: &str, fragment: &str) {
    app.visit("/menus")
        .await
        .hover("#file")
        .click(item)
        .assert_see_in("#action", item)
        .assert_fragment_is(fragment)
        .await;
}

cases!(picks_menu_item {
    picking_new_file: ("New file", "new"),
    picking_open_file: ("Open file", "open"),
});

#[laravel::test]
async fn hovering_away_closes_the_menu(app: Application) {
    app.visit("/menus")
        .await
        .hover("#file")
        .assert_visible("#menu-new")
        .hover(":is(h1)")
        .assert_missing("#menu-new")
        .await;
}

#[laravel::test]
async fn hover_shows_a_tip(app: Application) {
    app.visit("/menus")
        .await
        .assert_missing("#tip")
        .hover("#tooltip-target")
        .assert_visible("#tip")
        .assert_see_in("#hovered", "Hovered the tip target")
        .assert_attribute("#tooltip-target", "title", "native tooltip")
        .await;
}

#[laravel::test]
async fn moving_away_hides_the_tip(app: Application) {
    app.visit("/menus")
        .await
        .hover("#tooltip-target")
        .assert_visible("#tip")
        .hover("#canvas")
        .assert_missing("#tip")
        .assert_see_in("#hovered", "Hovered the tip target")
        .await;
}

#[laravel::test]
async fn a_right_click_opens_the_context_menu(app: Application) {
    app.visit("/menus")
        .await
        .assert_missing("#context")
        .right_click("#canvas")
        .assert_visible("#context")
        .assert_see("0 left clicks")
        .await;
}

/// Each context menu action is chosen after a right click.
async fn chooses_action(app: Application, action: &str) {
    app.visit("/menus")
        .await
        .right_click("#canvas")
        .press(action)
        .assert_see_in("#action", &format!("Chose {}", action.to_lowercase()))
        .assert_missing("#context")
        .await;
}

cases!(chooses_action {
    choosing_copy: ("Copy"),
    choosing_paste: ("Paste"),
});

#[laravel::test]
async fn the_context_menu_opens_where_the_mouse_is(app: Application) {
    let page = app.visit("/menus").await.right_click("#canvas").assert_visible("#context").await;
    let inside = page
        .script("() => { const c = document.getElementById('canvas').getBoundingClientRect(); const m = document.getElementById('context').getBoundingClientRect(); return m.left >= c.left && m.left <= c.right && m.top >= c.top && m.top <= c.bottom; }")
        .await;

    assert_eq!(inside, json!(true));
}

/// Left clicks count, and close the context menu.
async fn counts_clicks(app: Application, clicks: usize) {
    let mut page = app.visit("/menus").await;
    for _ in 0..clicks {
        page = page.click("#canvas").await;
    }

    page.assert_see_in("#clicks", &format!("{clicks} left clicks")).await;
}

cases!(counts_clicks {
    one_left_click: (1),
    three_left_clicks: (3),
});

#[laravel::test]
async fn a_left_click_closes_the_context_menu(app: Application) {
    app.visit("/menus")
        .await
        .right_click("#canvas")
        .assert_visible("#context")
        .click("#canvas")
        .assert_missing("#context")
        .assert_see("1 left clicks")
        .await;
}
