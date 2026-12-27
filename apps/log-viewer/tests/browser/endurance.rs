//! Long tests: many steps, many awaits, many navigations, many tabs, and many visits at once.

use crate::support::*;

#[laravel::test]
async fn a_chain_of_1_000_steps_runs_at_a_steady_pace(app: Application) {
    let page = app.visit("/incidents/1").await;

    // Every hundredth step keeps the time, so the test can compare the first hundred with the last.
    let mut steps = page.execute("window.marks = [performance.now()]");
    for round in 1..=333 {
        let note = format!("Seen by {round} people");
        steps = steps.fill("note", &note).assert_value("#note", &note).assert_see_in("#note-length", &format!("{} characters", note.len()));
        if round % 33 == 0 {
            steps = steps.execute("window.marks.push(performance.now())");
        }
    }
    within(28000, "1,000 steps in one chain", steps).await;

    let marks: Vec<f64> = page.script("window.marks").await;
    assert_eq!(marks.len(), 11);
    let (first, last): (u128, u128) = ((marks[1] - marks[0]) as u128, (marks[10] - marks[9]) as u128);
    eprintln!("TIMING 100 steps of a chain of 1,000: the first part took {first} ms and the last {last} ms");
    assert!(last <= first * 3 + 250, "100 steps of a chain of 1,000 slowed down from {first} ms to {last} ms");
    page.assert_value("note", "Seen by 333 people").await;
}

#[laravel::test]
async fn three_hundred_awaits_run_at_a_steady_pace(app: Application) {
    let page = app.visit("/incidents/1").await;
    let mut times = Vec::new();

    let started = Instant::now();
    for round in 1..=150 {
        let note = format!("Round {round}");
        times.push(timed(page.fill("Note", &note)).await.1);
        times.push(timed(page.assert_value("note", &note).assert_see_in("#note-length", &format!("{} characters", note.len()))).await.1);
    }
    let took = started.elapsed().as_millis();

    eprintln!("TIMING 300 awaits: {took} ms");
    assert!(took <= 60000, "300 awaits took {took} ms");
    let (first, last): (u128, u128) = (times[..50].iter().sum(), times[250..].iter().sum());
    eprintln!("TIMING 50 of 300 awaits: the first part took {first} ms and the last {last} ms");
    assert!(last <= first * 3 + 250, "50 of 300 awaits slowed down from {first} ms to {last} ms");
}

#[laravel::test]
async fn two_hundred_navigations_in_one_visit_stay_fast(app: Application) {
    let page = app.visit("/incidents").await;
    let mut times = Vec::new();

    for incident in 1..=200 {
        let steps = page.navigate(format!("/incidents/{incident}")).assert_see_in(":is(h1)", &format!("INC-{incident:04}")).fill("note", "Checked");
        times.push(timed(steps).await.1);
    }

    eprintln!("TIMING 200 navigations: {} ms", times.iter().sum::<u128>());
    let (first, last): (u128, u128) = (times[..20].iter().sum(), times[180..].iter().sum());
    eprintln!("TIMING 20 of 200 navigations: the first part took {first} ms and the last {last} ms");
    assert!(last <= first * 3 + 250, "20 of 200 navigations slowed down from {first} ms to {last} ms");
    // The history still holds every page, and the driver still knows which one it's on.
    page.back().assert_path_is("/incidents/199").back().back().assert_path_is("/incidents/197").assert_see_in(":is(h1)", "INC-0197").assert_no_javascript_errors().await;
}

#[laravel::test]
async fn twenty_tabs_open_in_one_visit(app: Application) {
    let page = app.visit("/incidents").await;

    let started = Instant::now();
    for incident in 1..=19 {
        page.switch_to_tab(0).click(&format!("#open-{incident}")).assert_tab_count(incident + 1).assert_see_in(":is(h1)", &format!("INC-{incident:04}")).await;
    }
    eprintln!("TIMING open 19 tabs: {} ms", started.elapsed().as_millis());

    within(1000, "switch to the last of 20 tabs", page.assert_tab_count(20).switch_to_tab(19).assert_path_is("/incidents/19").assert_see_in(":is(h1)", "INC-0019")).await;

    // Each tab keeps what was typed into it, whatever the other tabs did since.
    let started = Instant::now();
    for tab in 1..=19 {
        page.switch_to_tab(tab).fill("note", format!("Typed in tab {tab}")).await;
    }
    for tab in (1..=19).rev() {
        page.switch_to_tab(tab).assert_value("note", &format!("Typed in tab {tab}")).assert_see_in(":is(h1)", &format!("INC-{tab:04}")).assert_path_is(&format!("/incidents/{tab}")).await;
    }
    eprintln!("TIMING steps in each of 20 tabs: {} ms", started.elapsed().as_millis());
    page.switch_to_tab(0).assert_path_is("/incidents").assert_count("#incidents li", 30).assert_tab_count(20).await;
}

#[laravel::test]
async fn fifteen_visits_open_at_once_keep_apart(app: Application) {
    let started = Instant::now();
    let mut pages = Vec::new();
    for incident in 1..=15 {
        pages.push(app.visit(format!("/incidents/{incident}")).await);
    }
    eprintln!("TIMING open 15 visits: {} ms", started.elapsed().as_millis());

    let started = Instant::now();
    for round in 1..=3 {
        for (index, page) in pages.iter().enumerate() {
            page.append("note", format!("{}{round}", (b'a' + index as u8) as char)).await;
        }
        // The last visit to open is no more "current" than the first.
        for (index, page) in pages.iter().enumerate().rev() {
            let letter = (b'a' + index as u8) as char;
            let note: String = (1..=round).map(|round| format!("{letter}{round}")).collect();
            page.assert_value("note", &note).assert_see_in(":is(h1)", &format!("INC-{:04}", index + 1)).assert_tab_count(1).await;
        }
    }
    eprintln!("TIMING 135 steps across 15 visits: {} ms", started.elapsed().as_millis());
    assert!(started.elapsed().as_millis() <= 60000);
}

#[laravel::test]
async fn pages_that_a_test_drops_close_with_its_next_visit(app: Application) {
    let watcher = app.visit("/diagnostics?watch=true").await;
    let mut tails = Vec::new();
    for _ in 0..5 {
        tails.push(app.visit("/logs?rows=20").press("Follow tail").assert_see("Inspect 25").await);
    }
    watcher.assert_see_in("#open-streams", "5 live tails open").await;

    drop(tails);
    let next = within(1000, "a visit that closes 5 others", app.visit("/incidents")).await;

    // The server sees each tail's connection close, which only the end of its browser context does.
    watcher.assert_see_in("#open-streams", "0 live tails open").await;
    next.assert_count("#incidents li", 30).await;
}
