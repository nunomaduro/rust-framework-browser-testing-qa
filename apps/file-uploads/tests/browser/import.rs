use crate::support::*;

#[laravel::test]
async fn importing_with_a_header_skips_it(app: Application) {
    app.visit("/import")
        .await
        .attach("contacts", fixture("contacts.csv"))
        .check("skip_header")
        .press("Import contacts")
        .assert_title("Imported")
        .assert_see("Imported 3 contacts from contacts.csv")
        .assert_count("#contacts tr", 3)
        .assert_see_in("#contacts", "abigail@example.com")
        .assert_dont_see_in("#contacts", "name")
        .await;
}

#[laravel::test]
async fn importing_without_skipping_keeps_the_header_row(app: Application) {
    let page = app
        .visit("/import")
        .await
        .attach("contacts", fixture("contacts.csv"))
        .press("Import contacts")
        .assert_see("Imported 4 contacts")
        .await;

    assert_eq!(page.text("#contacts tr:first-child .name").await, "name");
    assert_eq!(page.text("#contacts tr:last-child .email").await, "jess@example.com");
}

#[laravel::test]
async fn importing_another_file_starts_over(app: Application) {
    app.visit("/import")
        .await
        .attach("contacts", fixture("contacts.csv"))
        .check("skip_header")
        .press("Import contacts")
        .click("Import another file")
        .assert_path_is("/import")
        .assert_not_checked("skip_header")
        .await;
}

/// A file that isn't a CSV by name, or holds no rows, is refused.
async fn rejects(app: Application, file: &str, skip: bool, message: &str) {
    let mut page = app.visit("/import").await.attach("contacts", fixture(file));
    if skip {
        page = page.check("skip_header");
    }

    page.press("Import contacts")
        .assert_path_is("/import")
        .assert_see_in("#contacts-error", message)
        .await;
}

cases!(rejects {
    a_text_file_is_not_a_csv: ("notes.txt", false, "must have one of the following extensions"),
    a_pdf_is_not_a_csv: ("report.pdf", false, "must have one of the following extensions"),
    a_header_only_csv_has_no_contacts: ("empty.csv", true, "The file has no contacts."),
});

#[laravel::test]
async fn a_header_only_csv_without_skipping_imports_the_header(app: Application) {
    app.visit("/import")
        .await
        .attach("contacts", fixture("empty.csv"))
        .press("Import contacts")
        .assert_see("Imported 1 contacts from empty.csv")
        .await;
}

#[laravel::test]
async fn no_file_is_rejected(app: Application) {
    app.visit("/import")
        .await
        .press("Import contacts")
        .assert_see_in("#contacts-error", "The contacts field is required.")
        .await;
}

#[laravel::test]
async fn a_rejected_import_keeps_the_checkbox(app: Application) {
    app.visit("/import")
        .await
        .attach("contacts", fixture("notes.txt"))
        .check("skip_header")
        .press("Import contacts")
        .assert_present("#contacts-error")
        .assert_checked("skip_header")
        .await;
}

#[laravel::test]
async fn a_file_input_can_be_found_by_its_label_id(app: Application) {
    app.visit("/import")
        .await
        .attach("#contacts", fixture("contacts.csv"))
        .assert_script("document.getElementById('contacts').files[0].name", "contacts.csv")
        .await;
}

/// Each CSV imports its rows, with the header skipped.
async fn imports(app: Application, file: &str, count: usize, name: &str, email: &str) {
    app.visit("/import")
        .await
        .attach("contacts", fixture(file))
        .check("skip_header")
        .press("Import contacts")
        .assert_see(&format!("Imported {count} contacts from {file}"))
        .assert_count("#contacts tr", count)
        .assert_see_in("#contacts", name)
        .assert_see_in("#contacts", email)
        .await;
}

cases!(imports {
    importing_windows_line_endings: ("windows.csv", 2, "Abigail", "abigail@example.com"),
    importing_skips_blank_lines: ("blank-lines.csv", 2, "Jess", "jess@example.com"),
    importing_unicode_names: ("unicode.csv", 2, "山田太郎", "yamada@example.jp"),
    importing_accented_names: ("unicode.csv", 2, "Zoë Brontë", "zoe@example.com"),
    importing_one_row: ("one.csv", 1, "Solo", "solo@example.com"),
    importing_twenty_five_rows: ("many.csv", 25, "Person 25", "person25@example.com"),
    importing_markup_shows_it_as_text: ("markup.csv", 1, "<b>Bold</b>", "bold@example.com"),
    importing_an_uppercase_extension: ("CONTACTS.CSV", 1, "Taylor", "taylor@example.com"),
    importing_a_row_without_an_email: ("no-email.csv", 1, "No Email", "No Email"),
});

#[laravel::test]
async fn markup_in_a_csv_does_not_run(app: Application) {
    app.visit("/import")
        .await
        .attach("contacts", fixture("markup.csv"))
        .check("skip_header")
        .press("Import contacts")
        .assert_not_present("#contacts b")
        .assert_no_javascript_errors()
        .await;
}

#[laravel::test]
async fn a_csv_over_ten_kilobytes_is_rejected(app: Application) {
    app.visit("/import")
        .await
        .attach("contacts", fixture("too-big.csv"))
        .press("Import contacts")
        .assert_see_in("#contacts-error", "10 kilobytes")
        .await;
}

/// Files that aren't named `.csv` are refused, whatever they hold.
async fn not_csv(app: Application, file: &str) {
    app.visit("/import")
        .await
        .attach("contacts", fixture(file))
        .press("Import contacts")
        .assert_present("#contacts-error")
        .assert_path_is("/import")
        .await;
}

cases!(not_csv {
    an_image_is_not_a_csv: ("avatar.png"),
    a_gif_is_not_a_csv: ("anim.gif"),
    an_svg_is_not_a_csv: ("script.svg"),
    a_text_file_named_png_is_not_a_csv: ("fake.png"),
});

#[laravel::test]
async fn going_back_from_the_result_returns_to_the_form(app: Application) {
    app.visit("/import")
        .await
        .attach("contacts", fixture("one.csv"))
        .press("Import contacts")
        .assert_see("Imported")
        .back()
        .assert_path_is("/import")
        .assert_see("CSV file")
        .await;
}

#[laravel::test]
async fn reading_the_imported_rows_in_order(app: Application) {
    let page = app
        .visit("/import")
        .await
        .attach("contacts", fixture("many.csv"))
        .check("skip_header")
        .press("Import contacts")
        .await;

    assert_eq!(page.text("#contacts tr:first-child .name").await, "Person 01");
    assert_eq!(page.text("#contacts tr:nth-child(13) .email").await, "person13@example.com");
}

#[laravel::test]
async fn clicking_the_header_label_checks_it(app: Application) {
    app.visit("/import")
        .await
        .click("First row is a header")
        .assert_checked("skip_header")
        .await;
}

#[laravel::test]
async fn the_nav_reaches_every_upload_page(app: Application) {
    app.visit("/import")
        .await
        .click("Avatar")
        .assert_path_is("/avatar")
        .click("Documents")
        .assert_path_is("/documents")
        .click("Import")
        .assert_path_is("/import")
        .await;
}
