//! What an operator does with 20,000 rows: filter, select, inspect, follow, and export.

use crate::support::*;

#[laravel::test]
async fn errors_are_filtered_and_all_selected(app: Application) {
    let page = app.visit(BIG).await;

    within(9000, "filter 20,000 rows to a level", page.select("Level", "Error").assert_see_in("#shown", "2,000 of 20,000 entries")).await;
    within(7500, "select all that's shown", page.check("Select all").assert_see_in("#selected", "2,000 selected")).await;

    let (checked, wrong): (u32, u32) = page.script("[document.querySelectorAll('#log :checked').length, document.querySelectorAll('#log tr:not([data-level=error]) :checked').length]").await;
    assert_eq!((checked, wrong), (2000, 0));
    page.assert_checked("select-all").assert_checked(("ids[]", "20000")).assert_not_checked(("ids[]", "19999")).await;

    within(18000, "show every level again", page.select("level", "All levels").assert_see_in("#shown", "20,000 of 20,000 entries")).await;
    page.assert_indeterminate("select-all").assert_see_in("#selected", "2,000 selected").assert_visible("[data-row='19999']").await;
}

#[laravel::test]
async fn a_rows_drawer_shows_the_entry_the_server_holds(app: Application) {
    let page = app.visit(BIG).await;
    let Entry { time, service, host, message, trace, .. } = entry(19999);

    page.assert_missing("#drawer").await;
    within(8000, "open the drawer of row 19,999", page.click("[data-row='19999'] .inspect").assert_see_in("#drawer :is(h2)", "Entry 19999")).await;

    page.assert_see_in("#drawer [data-field=time]", &time)
        .assert_see_in("#drawer [data-field=level]", "debug")
        .assert_see_in("#drawer [data-field=service]", service)
        .assert_see_in("#drawer [data-field=host]", &host)
        .assert_see_in("#drawer [data-field=message]", &message)
        .assert_see_in("#drawer [data-field=trace]", &trace)
        .press("Close details")
        .assert_missing("#drawer")
        .await;
}

#[laravel::test]
async fn the_tail_adds_entries_to_20_000_rows_for_a_second(app: Application) {
    let load = app.swap(Load::default());
    let page = app.visit(BIG).select("level", "warn").assert_see_in("#shown", "4,000 of 20,000 entries").await;

    // Fifty entries take the stream a second. Ten of them are warnings, which the filter shows.
    within(15000, "follow the tail for a second", page.press("Follow tail").assert_see_in("[data-row='20042']", &entry(20042).message).assert_present("[data-row='20050']")).await;

    // One script reads the rows, since the tail goes on.
    let (ids, shown): (Vec<u32>, u32) = page.script("[[...document.querySelectorAll('tr[data-tailed]')].map((row) => Number(row.dataset.row)), document.querySelectorAll('tr[data-tailed]:not([hidden])').length]").await;
    assert!(ids.len() >= 50 && ids.iter().copied().eq(20001..=20000 + ids.len() as u32), "the tail added {ids:?}");
    assert_eq!(shown as usize, ids.iter().filter(|id| matches!(*id % 10, 1 | 2)).count());
    page.assert_missing("[data-row='20050']").assert_visible("[data-row='20042']").assert_dont_see(&entry(20050).message).await;
    assert_eq!(load.tails.total(), 1);
}

#[laravel::test]
async fn the_export_holds_every_entry_of_the_level(app: Application) {
    let page = app.visit(BIG).await;

    page.select("level", "error").assert_attribute("#export", "href", "/logs/export?rows=20000&level=error").await;
    // The click starts a download, which no step can read, so the test fetches the same file.
    within(8000, "click an export of 2,000 rows", page.click("Export CSV").assert_see_in("#shown", "2,000 of 20,000 entries")).await;

    let (name, csv): (String, String) = page
        .script("fetch(document.getElementById('export').href).then(async (response) => [response.headers.get('content-disposition'), await response.text()])")
        .await;
    assert!(name.contains("logs-error.csv"), "the file is named {name}");
    let expected: String = (1..=2000)
        .map(|error| {
            let id = error * 10;
            let Entry { time, level, service, host, message, .. } = entry(id);
            format!("{id},{time},{level},{service},{host},\"{message}\"\n")
        })
        .collect();
    assert!(csv == format!("id,time,level,service,host,message\n{expected}"), "the export of {} bytes isn't the 2,000 errors", csv.len());
}

#[laravel::test]
async fn the_export_of_20_000_rows_comes_whole(app: Application) {
    let page = app.visit(BIG).await;

    let csv: String = within(1000, "fetch an export of 20,000 rows", page.script("fetch(document.getElementById('export').href).then((response) => response.text())")).await;

    let expected: String = (1..=20000)
        .map(|id| {
            let Entry { time, level, service, host, message, .. } = entry(id);
            format!("{id},{time},{level},{service},{host},\"{message}\"\n")
        })
        .collect();
    assert_eq!(csv.lines().count(), 20001);
    assert!(csv == format!("id,time,level,service,host,message\n{expected}"), "the export of {} bytes isn't the 20,000 entries", csv.len());
}
