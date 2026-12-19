use crate::support::*;

#[laravel::test]
async fn the_page_starts_empty(app: Application) {
    let _disks = disks();

    app.visit("/documents")
        .await
        .assert_see_in("#count", "0 documents")
        .assert_see_in("#selected", "0 selected")
        .assert_attribute("#files", "multiple", "")
        .await;
}

/// One file from the `multiple` input uploads, with the type its contents show.
async fn uploads(app: Application, file: &str, kind: &str) {
    let _disks = disks();

    app.visit("/documents")
        .await
        .attach("files", fixture(file))
        .assert_see_in("#selected", "1 selected")
        .press("Upload")
        .assert_see_in("[role=status]", "Uploaded 1 files.")
        .assert_see_in("#count", "1 documents")
        .assert_see_in("@document-1", file)
        .assert_see_in("@document-1", kind)
        .await;
}

cases!(uploads {
    uploading_a_pdf: ("report.pdf", "pdf"),
    uploading_a_png_document: ("avatar.png", "png"),
    uploading_a_jpeg_document: ("photo.jpg", "jpg"),
    uploading_a_gif_document: ("anim.gif", "gif"),
});

#[laravel::test]
async fn several_files_upload_in_one_submission(app: Application) {
    let _disks = disks();

    app.visit("/documents")
        .await
        .attach_files("files", [fixture("report.pdf"), fixture("avatar.png"), fixture("anim.gif")])
        .assert_see_in("#selected", "3 selected")
        .press("Upload")
        .assert_see_in("[role=status]", "Uploaded 3 files.")
        .assert_see_in("#count", "3 documents")
        .assert_see_in("@document-1", "report.pdf")
        .assert_see_in("@document-2", "avatar.png")
        .assert_see_in("@document-3", "anim.gif")
        .await;
}

#[laravel::test]
async fn uploads_accumulate_across_submissions(app: Application) {
    let _disks = disks();

    app.visit("/documents")
        .await
        .attach("files", fixture("report.pdf"))
        .press("Upload")
        .attach("files", fixture("avatar.png"))
        .press("Upload")
        .attach("files", fixture("anim.gif"))
        .press("Upload")
        .assert_see_in("#count", "3 documents")
        .assert_see_in("@document-1", "report.pdf")
        .assert_see_in("@document-3", "anim.gif")
        .await;
}

#[laravel::test]
async fn the_size_shows_in_bytes(app: Application) {
    let _disks = disks();

    app.visit("/documents")
        .await
        .attach("files", fixture("report.pdf"))
        .press("Upload")
        .assert_see_in("@document-1", "45 bytes")
        .await;
}

#[laravel::test]
async fn uploading_nothing_is_rejected(app: Application) {
    let _disks = disks();

    app.visit("/documents")
        .await
        .press("Upload")
        .assert_present("#files-error")
        .assert_see_in("#count", "0 documents")
        .await;
}

/// A file of the wrong type or size is refused, and nothing is listed.
async fn rejects(app: Application, file: &str, message: &str) {
    let _disks = disks();

    app.visit("/documents")
        .await
        .attach("files", fixture(file))
        .press("Upload")
        .assert_see_in("#files-0-error", message)
        .assert_see_in("#count", "0 documents")
        .await;
}

cases!(rejects {
    a_text_document_is_rejected: ("notes.txt", "must be a file of type"),
    a_text_file_named_png_is_rejected: ("fake.png", "must be a file of type"),
    a_csv_document_is_rejected: ("contacts.csv", "must be a file of type"),
    an_svg_document_is_rejected: ("script.svg", "must be a file of type"),
    a_document_over_a_hundred_kilobytes_is_rejected: ("big.png", "100 kilobytes"),
});

#[laravel::test]
async fn a_rejected_upload_keeps_the_earlier_documents(app: Application) {
    let _disks = disks();

    app.visit("/documents")
        .await
        .attach("files", fixture("report.pdf"))
        .press("Upload")
        .attach("files", fixture("notes.txt"))
        .press("Upload")
        .assert_present("#files-0-error")
        .assert_see_in("#count", "1 documents")
        .await;
}

#[laravel::test]
async fn attaching_again_replaces_the_chosen_file(app: Application) {
    let _disks = disks();

    app.visit("/documents")
        .await
        .attach("files", fixture("report.pdf"))
        .attach("files", fixture("avatar.png"))
        .assert_see_in("#selected", "1 selected")
        .press("Upload")
        .assert_see_in("#count", "1 documents")
        .assert_see_in("@document-1", "avatar.png")
        .await;
}

/// The picker counts what was chosen, before anything uploads.
async fn counts_choice(app: Application, file: &str) {
    let _disks = disks();

    app.visit("/documents")
        .await
        .attach("files", fixture(file))
        .assert_see_in("#selected", "1 selected")
        .assert_script("document.getElementById('files').files[0].name", file)
        .await;
}

cases!(counts_choice {
    choosing_a_pdf_document: ("report.pdf"),
    choosing_a_csv_document: ("contacts.csv"),
    choosing_a_file_with_an_apostrophe: ("Taylor's photo.PNG"),
    choosing_an_svg_document: ("script.svg"),
});

#[laravel::test]
async fn documents_survive_a_reload(app: Application) {
    let _disks = disks();

    app.visit("/documents")
        .await
        .attach("files", fixture("report.pdf"))
        .press("Upload")
        .refresh()
        .assert_see_in("#count", "1 documents")
        .assert_dont_see("Uploaded 1 files.")
        .await;
}

#[laravel::test]
async fn an_upload_with_an_apostrophe_keeps_its_name(app: Application) {
    let _disks = disks();

    app.visit("/documents")
        .await
        .attach("files", fixture("Taylor's photo.PNG"))
        .press("Upload")
        .assert_see_in("@document-1", "Taylor's photo.PNG")
        .assert_see_in("@document-1", "png")
        .await;
}

/// Two uploads in a row list both, in order.
async fn uploads_two(app: Application, first: &str, second: &str) {
    let _disks = disks();

    app.visit("/documents")
        .await
        .attach("files", fixture(first))
        .press("Upload")
        .attach("files", fixture(second))
        .press("Upload")
        .assert_see_in("#count", "2 documents")
        .assert_see_in("@document-1", first)
        .assert_see_in("@document-2", second)
        .await;
}

cases!(uploads_two {
    a_pdf_then_a_png: ("report.pdf", "avatar.png"),
    a_jpeg_then_a_gif: ("photo.jpg", "anim.gif"),
    the_same_pdf_twice: ("report.pdf", "report.pdf"),
    a_gif_then_a_pdf: ("anim.gif", "report.pdf"),
});
