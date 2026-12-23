//! Every kind of step on a page whose script declares its own `navigation`, `history`, `Event`,
//! `Map`, or clock.

use crate::support::*;

async fn every_step_works(app: Application, globals: &str) {
    app.visit("/")
        .navigate(format!("/scripts/{globals}"))
        .assert_see("Extras")
        .assert_title("Extras")
        .fill("Breakfasts", "2")
        .assert_value("Breakfasts", "2")
        .type_in_slowly("Breakfasts", "0")
        .append("Breakfasts", "0")
        .check("Parking")
        .assert_checked("Parking")
        .select("Bed", "Twin")
        .assert_selected("Bed", "Twin")
        .press("Work out the total")
        .assert_see_in("#total", "Total €2414")
        .double_click("#total")
        .hover("#terms")
        .click("Terms")
        .assert_fragment_is("terms")
        .assert_visible("#terms")
        .back()
        .assert_script("location.hash", "")
        .back()
        .assert_path_is("/")
        .forward()
        .assert_path_is(&format!("/scripts/{globals}"))
        .refresh()
        .assert_see("Extras")
        .assert_no_javascript_errors()
        .await;
}

cases!(every_step_works {
    a_script_with_constants: ("const"),
    a_script_with_vars: ("var"),
    a_script_with_classes: ("classes"),
    a_script_with_functions: ("functions"),
    a_script_with_a_fake_clock: ("clock"),
    a_script_without_globals: ("none"),
});
