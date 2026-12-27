//! Text and selector lookups on 20,000 rows.

use crate::support::*;

#[laravel::test]
async fn text_in_the_last_of_20_000_rows_is_seen(app: Application) {
    let page = app.visit("/incidents").await;
    within(18000, "open 20,000 rows", page.navigate(BIG)).await;

    within(7000, "assert_see the last row", page.assert_see("Payment 20000 failed: card declined after 1 retries")).await;
    within(7000, "assert_see in another case and spacing", page.assert_see("payment  20000 FAILED")).await;
}

#[laravel::test]
async fn text_one_past_the_last_row_is_not_seen_after_one_scan(app: Application) {
    let page = app.visit(BIG).await;

    within(6000, "assert_dont_see absent text", page.assert_dont_see("Payment 20010 failed")).await;
    within(5500, "assert_dont_see_in absent text", page.assert_dont_see_in("#log", "user:20009")).await;
}

#[laravel::test]
async fn a_row_the_filter_hides_is_in_the_source_but_not_seen(app: Application) {
    let page = app.visit(BIG).await;

    page.assert_see("Request 19997 to /api/orders").select("level", "error").assert_see_in("#shown", "2,000 of 20,000 entries").await;

    within(6500, "assert_dont_see 18,000 hidden rows", page.assert_dont_see("Request 19997 to /api/orders")).await;
    within(5500, "assert_see among 18,000 hidden rows", page.assert_see("Payment 20000 failed")).await;
    within(1000, "assert_source_has a hidden row", page.assert_source_has("Request 19997 to /api/orders")).await;
    within(1000, "assert_missing a hidden row", page.assert_missing("[data-row='19997']").assert_present("[data-row='19997']")).await;
}

#[laravel::test]
async fn assert_see_in_reads_the_whole_table_one_row_and_every_row(app: Application) {
    let page = app.visit(BIG).await;

    within(9000, "assert_see_in the table", page.assert_see_in("#log", "Cache miss for key user:19999")).await;
    within(1000, "assert_see_in one row", page.assert_see_in("[data-row='19999']", "Cache miss for key user:19999")).await;
    within(1600, "assert_dont_see_in the row before", page.assert_dont_see_in("[data-row='19998']", "user:19999")).await;
    within(7000, "assert_see_in 20,000 rows", page.assert_see_in("#log tbody tr", "user:19999")).await;
}

#[laravel::test]
async fn an_exact_text_is_pressed_among_20_000_that_start_like_it(app: Application) {
    let page = app.visit(BIG).await;

    within(12000, "press by text, row 2,000", page.press("Inspect 2000").assert_see_in("#drawer", "Entry 2000")).await;
    page.assert_data_attribute("#drawer", "entry", "2000").assert_see_in("#drawer [data-field=trace]", &entry(2000).trace).await;

    within(11000, "click by text, row 20,000", page.click("Inspect 20000").assert_see_in("#drawer", "Entry 20000")).await;
    page.assert_data_attribute("#drawer", "entry", "20000").assert_see_in("#drawer [data-field=trace]", &entry(20000).trace).await;
}

#[laravel::test]
async fn press_takes_the_first_usable_of_2_000_buttons_with_one_label(app: Application) {
    let page = app.visit(BIG).await;

    page.assert_count(".ack", 2000).await;
    within(8500, "press the first usable of 2,000", page.press("Acknowledge")).await;
    within(9500, "click the first usable of 2,000", page.click("Acknowledge")).await;

    let acknowledged: Vec<String> = page.script("[...document.querySelectorAll('tr[data-acked]')].map((row) => row.dataset.row)").await;
    assert_eq!(acknowledged, ["10", "30", "40"]);
    page.assert_see_in("#acked", "3 acknowledged").await;
}

#[laravel::test]
async fn rows_far_down_are_counted_visible_and_present(app: Application) {
    let page = app.visit(BIG).await;

    within(1000, "assert_count 20,000 rows", page.assert_count("#log tbody tr", 20000)).await;
    within(1000, "assert_count by name", page.assert_count("ids[]", 20000)).await;
    within(1000, "assert_visible the last row", page.assert_visible("[data-row='20000']")).await;
    within(1000, "assert_present the last row", page.assert_present("[data-row='20000']")).await;
    within(1000, "assert_not_present one past it", page.assert_not_present("[data-row='20001']").assert_missing("[data-row='20001']")).await;
    page.assert_present("[data-row='20'] .ack").assert_missing("[data-row='20'] .ack").assert_visible("[data-row='30'] .ack").await;
}

#[laravel::test]
async fn the_text_of_20_000_rows_is_read_whole(app: Application) {
    let page = app.visit(BIG).await;

    let text = within(1000, "text of 20,000 rows", page.text("#log tbody")).await;

    let expected: String = (1..=20000).map(row_text).collect();
    assert_eq!(text.len(), expected.len());
    assert!(text == expected, "the text of the table isn't what the server rendered");
}

#[laravel::test]
async fn a_field_is_found_by_its_label_among_5_000(app: Application) {
    let page = app.visit("/incidents").await;
    within(4000, "open 5,000 labels", page.navigate("/fleet?thresholds=5000&hosts=10")).await;

    within(1400, "fill by a label that wraps", page.fill("Alert threshold for web-05000", "77")).await;
    within(2500, "fill by a label with `for`", page.fill("Alert threshold for web-04999", "66")).await;

    within(1000, "assert_value by label", page.assert_value("Alert threshold for web-05000", "77")).await;
    page.assert_value("threshold-05000", "77")
        .assert_value("#threshold-04999", "66")
        .assert_value("Alert threshold for web-04998", "53")
        .assert_see_in("#changed", "2 thresholds changed")
        .await;
}

/// The times of a step at 1,000, 5,000, and 20,000 rows.
struct Growth {
    step: &'static str,
    times: Vec<u128>,
}

impl Growth {
    /// Twenty times the rows may cost eighty times the time, with a floor for a step too quick to measure.
    fn check(&self) {
        let (small, big) = (self.times[0], self.times[2]);
        eprintln!("TIMING {} at 1,000, 5,000, and 20,000 rows: {:?} ms", self.step, self.times);
        assert!(big <= 80 * small.max(25), "{} took {small} ms at 1,000 rows and {big} ms at 20,000", self.step);
    }
}

#[laravel::test]
async fn the_cost_of_a_lookup_grows_no_faster_than_the_page(app: Application) {
    let steps = ["assert_see", "assert_dont_see", "press by text", "click by selector", "assert_count", "content"];
    let mut growth: Vec<Growth> = steps.into_iter().map(|step| Growth { step, times: Vec::new() }).collect();

    for rows in [1000, 5000, 20000] {
        let page = app.visit(format!("/logs?rows={rows}")).await;
        let last = format!("Cache miss for key user:{}", rows - 1);

        growth[0].times.push(timed(page.assert_see(&last)).await.1);
        growth[1].times.push(timed(page.assert_dont_see(&format!("user:{}", rows + 9))).await.1);
        growth[2].times.push(timed(page.press(&format!("Inspect {rows}"))).await.1);
        growth[3].times.push(timed(page.click(&format!("{} .inspect", format!("[data-row='{}']", rows - 1)))).await.1);
        growth[4].times.push(timed(page.assert_count("#log tbody tr", rows as usize)).await.1);
        growth[5].times.push(timed(page.content()).await.1);
        page.assert_see_in("#drawer", &format!("Entry {}", rows - 1)).await;
    }

    growth.iter().for_each(Growth::check);
}
