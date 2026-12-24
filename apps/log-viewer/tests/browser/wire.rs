//! Large values between the browser and the test.

use std::path::PathBuf;

use serde::Deserialize;

use crate::support::*;

#[derive(Debug, Deserialize, PartialEq)]
struct Row {
    id: u32,
    level: String,
    message: String,
}

#[laravel::test]
async fn a_script_returns_100_000_entries(app: Application) {
    let page = app.visit(logs(10)).await;

    let rows: Vec<Row> = within(6500, "script returning 100,000 entries",
        page.script("Array.from({ length: 100000 }, (_, index) => ({ id: index + 1, level: ['error', 'warn', 'info', 'debug'][index % 4], message: `Entry ${index + 1} of the é batch` }))"),
    )
    .await;

    assert_eq!(rows.len(), 100_000);
    assert_eq!(rows[0], Row { id: 1, level: "error".to_owned(), message: "Entry 1 of the é batch".to_owned() });
    assert_eq!(rows[99_999], Row { id: 100_000, level: "debug".to_owned(), message: "Entry 100000 of the é batch".to_owned() });
    assert!(rows.iter().enumerate().all(|(index, row)| row.id as usize == index + 1));
}

#[laravel::test]
async fn a_script_returns_a_string_of_5_mb(app: Application) {
    let page = app.visit(logs(10)).await;

    let text: String = within(2000, "script returning 5 MB", page.script("'start ' + 'log line €\\n'.repeat(500000) + '\\u{1F525} end'")).await;

    assert_eq!(text.len(), 6 + 13 * 500_000 + 8);
    assert!(text.starts_with("start log line €\nlog line €\n") && text.ends_with("log line €\n🔥 end"));
}

#[laravel::test]
async fn the_content_of_a_20_mb_page_comes_whole(app: Application) {
    let page = opened(&app).await;
    within(16000, "open a page of 20 MB", page.navigate("/incidents/4/raw?mb=20")).await;

    let content = within(4000, "content of 20 MB", page.content()).await;

    assert!(content.len() >= 20 * 1024 * 1024, "the content holds {} bytes", content.len());
    assert!(content.starts_with("<!DOCTYPE html><html lang=\"en\"><head>") && content.trim_end().ends_with("</body></html>"));
    let lines = content.matches(" ms trace=").count();
    assert_eq!(content.matches("<pre>").count() * 1000, lines);
    assert!(content.contains(&format!("<p id=\"end\">End of dump: {lines} lines</p>")));

    within(1300, "assert_source_has in 20 MB", page.assert_source_has(&format!("GET /api/orders/{lines} 200")).assert_source_missing(&format!("GET /api/orders/{} 200", lines + 1))).await;
    within(17000, "assert_see in 20 MB", page.assert_see(&format!("End of dump: {lines} lines")).assert_see(&format!("GET /api/orders/{lines} 200"))).await;
}

#[laravel::test]
async fn execute_runs_a_script_of_1_mb(app: Application) {
    let page = app.visit(logs(10)).await;
    let numbers: Vec<String> = (0..150_000).map(|number| number.to_string()).collect();
    let script = format!("window.hosts = [{}]; document.title = `${{window.hosts.length}} hosts`", numbers.join(", "));
    assert!(script.len() > 1024 * 1024);

    within(1000, "execute 1 MB", page.execute(&script)).await;

    page.assert_title("150000 hosts").assert_script("window.hosts.at(-1) + window.hosts.reduce((sum, host) => sum + host, 0)", 149_999_u64 + 11_249_925_000).await;
}

#[laravel::test]
async fn assert_script_compares_an_array_of_20_000(app: Application) {
    let page = app.visit(BIG).await;
    let rows = "[...document.querySelectorAll('#log tbody tr')].map((row) => Number(row.dataset.row))";

    within(1000, "assert_script with 20,000 numbers", page.assert_script(rows, (1..=20000).collect::<Vec<u32>>())).await;

    let messages: Vec<String> = (1..=20000).map(|id| entry(id).message).collect();
    within(1000, "assert_script with 20,000 strings", page.assert_script("[...document.querySelectorAll('#log .message')].map((cell) => cell.textContent)", messages)).await;
}

#[laravel::test]
async fn the_source_of_20_000_rows_is_searched_without_the_drivers_marks(app: Application) {
    let page = app.visit(BIG).await;

    // The click leaves the driver's mark on the button, which the source must not show.
    page.click("[data-row='20000'] .inspect").assert_see_in("#drawer", "Entry 20000").assert_script("document.querySelectorAll('[data-laravel-browser]').length", 1).await;

    within(1000, "assert_source_has the last row", page.assert_source_has("<tr data-row=\"20000\" data-level=\"error\">").assert_source_missing("data-row=\"20001\"")).await;
    within(1800, "assert_source_in_has the table", page.assert_source_in_has("#log", "class=\"inspect\">Inspect 20000</button>").assert_source_in_missing(&row(19999), "Acknowledge")).await;
    within(1000, "assert_source_missing the mark", page.assert_source_missing("data-laravel-browser")).await;
    let content = within(1900, "content of 20,000 rows", page.content()).await;
    let (_, rows) = content.split_once("<tbody>").expect("the table has a body");
    let (rows, _) = rows.split_once("</tbody>").expect("the table's body ends");
    assert_eq!(rows.matches("<tr data-row=").count(), 20000);
    assert!(!content.contains("data-laravel-browser"));
}

/// Write files of the given sizes for a test, each with bytes of its own.
fn files(test: &str, sizes: &[usize]) -> Vec<(PathBuf, Attachment)> {
    let directory = std::env::temp_dir().join(format!("log-viewer-{test}-{}", std::process::id()));
    std::fs::create_dir_all(&directory).expect("the directory can be made");

    sizes
        .iter()
        .enumerate()
        .map(|(index, size)| {
            let name = format!("capture-{:02}.bin", index + 1);
            let bytes: Vec<u8> = (0..*size).map(|offset| ((offset * 31 + index * 7 + offset / 4093) % 256) as u8).collect();
            let path = directory.join(&name);
            std::fs::write(&path, &bytes).expect("the file can be written");

            (path, Attachment { incident: 5, name, size: *size as u64, checksum: checksum(&bytes) })
        })
        .collect()
}

#[laravel::test]
async fn twenty_files_are_attached_at_once(app: Application) {
    let received = app.swap(Attachments::default());
    let sizes: Vec<usize> = (1..=20).map(|file| file * 10_007).collect();
    let (paths, expected): (Vec<PathBuf>, Vec<Attachment>) = files("twenty", &sizes).into_iter().unzip();
    let page = app.visit("/incidents/5/attachments").await;

    within(1000, "attach 20 files", page.attach("files[]", &paths)).await;
    page.assert_script("document.getElementById('files').files.length", 20).await;
    within(1000, "upload 20 files", page.press("Attach").assert_see("Attached 20 files.")).await;

    page.assert_count("#attached li", 20).assert_see_in("#attached", &format!("capture-20.bin, 200140 bytes, checksum {}", expected[19].checksum)).await;
    assert_eq!(*received.all(), expected);
    let _ = std::fs::remove_dir_all(paths[0].parent().expect("the file is in a directory"));
}

#[laravel::test]
async fn a_file_of_10_mb_arrives_whole(app: Application) {
    let received = app.swap(Attachments::default());
    let (paths, expected): (Vec<PathBuf>, Vec<Attachment>) = files("large", &[10 * 1024 * 1024 + 17]).into_iter().unzip();
    let page = app.visit("/incidents/5/attachments").await;

    within(1000, "attach 10 MB", page.attach("Files", &paths[0])).await;
    within(1200, "upload 10 MB", page.press("Attach").assert_see("Attached 1 files.")).await;

    page.assert_see_in("#attached", &format!("capture-01.bin, 10485777 bytes, checksum {}", expected[0].checksum)).await;
    assert_eq!(*received.all(), expected);
    let _ = std::fs::remove_dir_all(paths[0].parent().expect("the file is in a directory"));
}
