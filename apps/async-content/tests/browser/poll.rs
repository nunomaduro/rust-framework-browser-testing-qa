use crate::support::*;

/// Polling reaches the end of the job, a quarter at a time.
async fn finishes(app: Application) {
    app.visit("/poll")
        .await
        .assert_see_in("#percent", "100%")
        .assert_visible("#result")
        .assert_see_link("Download")
        .assert_script("document.getElementById('bar').value", 100)
        .await;
}

cases!(finishes {
    the_job_finishes: (),
    the_job_finishes_for_another_visitor: (),
    the_job_finishes_for_a_third_visitor: (),
});

#[laravel::test]
async fn the_job_starts_at_zero(app: Application) {
    app.visit("/poll").await.assert_present("#bar[value='0']").assert_missing("#result").await;
}

#[laravel::test]
async fn the_download_appears_only_when_done(app: Application) {
    app.visit("/poll")
        .await
        .assert_missing("#download")
        .click("Download")
        .assert_fragment_is("download")
        .await;
}

#[laravel::test]
async fn a_finished_job_stays_finished_after_a_refresh(app: Application) {
    app.visit("/poll")
        .await
        .assert_see("Your export is ready.")
        .refresh()
        .assert_see_in("#percent", "100%")
        .assert_visible("#result")
        .await;
}
