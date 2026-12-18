use crate::support::*;

#[laravel::test]
async fn an_admin_sees_the_admin_area(app: Application) {
    let ada = admin("Ada", "ada@example.com").await;

    app.visit("/dashboard")
        .acting_as(&ada)
        .await
        .assert_see_link("Admin area")
        .click("Admin area")
        .assert_path_is("/admin")
        .assert_title("Admin")
        .assert_see("Only administrators see this, Ada.")
        .await;
}

#[laravel::test]
async fn a_regular_user_has_no_admin_link(app: Application) {
    let taylor = user("Taylor", "taylor@example.com").await;

    app.visit("/dashboard")
        .acting_as(&taylor)
        .await
        .assert_see("Hello, Taylor")
        .assert_dont_see_link("Admin area")
        .await;
}

#[laravel::test]
async fn a_regular_user_is_forbidden_from_the_admin_area(app: Application) {
    let taylor = user("Taylor", "taylor@example.com").await;

    app.visit("/admin")
        .acting_as(&taylor)
        .await
        .assert_path_is("/admin")
        .assert_see("403")
        .assert_dont_see("Only administrators see this")
        .await;
}

#[laravel::test]
async fn a_forbidden_user_is_still_signed_in(app: Application) {
    let taylor = user("Taylor", "taylor@example.com").await;

    app.visit("/admin")
        .acting_as(&taylor)
        .await
        .assert_see("403")
        .navigate("/dashboard")
        .assert_see("Hello, Taylor")
        .await;
}

#[laravel::test]
async fn an_admin_who_signs_in_through_the_form_reaches_the_admin_area(app: Application) {
    admin("Ada", "ada@example.com").await;

    sign_in_from(&app, "/login", "ada@example.com", "password")
        .await
        .click("Admin area")
        .assert_see("Only administrators see this, Ada.")
        .await;
}
