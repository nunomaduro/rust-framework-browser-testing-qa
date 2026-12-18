use crate::support::*;

#[laravel::test]
async fn the_page_starts_without_an_avatar(app: Application) {
    let _disks = disks();

    app.visit("/")
        .await
        .assert_path_is("/avatar")
        .assert_see_in("#none", "No avatar yet")
        .assert_see_in("#chosen", "No file chosen")
        .assert_button_disabled("Save avatar")
        .assert_missing("#preview")
        .assert_present("#avatar")
        .await;
}

#[laravel::test]
async fn choosing_a_file_previews_it_before_upload(app: Application) {
    let _disks = disks();

    app.visit("/avatar")
        .await
        .attach("avatar", fixture("avatar.png"))
        .assert_see_in("#chosen", "avatar.png (316 bytes)")
        .assert_button_enabled("Save avatar")
        .assert_visible("#preview")
        .assert_script("new Promise((r) => { const i = document.getElementById('preview'); i.complete ? r(i.naturalWidth) : i.onload = () => r(i.naturalWidth); })", 64)
        .await;
}

#[laravel::test]
async fn choosing_another_file_replaces_the_first(app: Application) {
    let _disks = disks();

    app.visit("/avatar")
        .await
        .attach("avatar", fixture("avatar.png"))
        .attach("avatar", fixture("photo.jpg"))
        .assert_see_in("#chosen", "photo.jpg")
        .assert_script("document.getElementById('avatar').files.length", 1)
        .await;
}

/// An image uploads, is stored on the public disk, and shows back at its size.
async fn uploads(app: Application, file: &str, width: u32, content_type: &str, stored: &str) {
    let (public, _local) = disks();

    app.visit("/avatar")
        .await
        .attach("avatar", fixture(file))
        .press("Save avatar")
        .assert_path_is("/avatar")
        .assert_see_in("[role=status]", &format!("Avatar saved: {file}"))
        .assert_see_in("[role=status]", content_type)
        .assert_see_in("#current-name", file)
        .assert_visible("#current")
        .assert_attribute_contains("#current", "src", "/storage/avatars/current.")
        .assert_script("new Promise((r) => { const i = document.getElementById('current'); i.complete ? r(i.naturalWidth) : i.onload = () => r(i.naturalWidth); })", width)
        .await;

    public.assert_exists(stored).await;
}

cases!(uploads {
    uploading_a_png: ("avatar.png", 64, "image/png", "avatars/current.png"),
    uploading_a_jpeg: ("photo.jpg", 120, "image/jpeg", "avatars/current.jpg"),
    uploading_a_gif: ("anim.gif", 32, "image/gif", "avatars/current.gif"),
    uploading_a_file_with_an_apostrophe_and_space: ("Taylor's photo.PNG", 48, "image/png", "avatars/current.png"),
});

#[laravel::test]
async fn the_status_reports_the_size(app: Application) {
    let _disks = disks();

    app.visit("/avatar")
        .await
        .attach("avatar", fixture("avatar.png"))
        .press("Save avatar")
        .assert_see_in("[role=status]", "(316 bytes, image/png)")
        .await;
}

#[laravel::test]
async fn a_caption_goes_with_the_upload(app: Application) {
    let _disks = disks();

    app.visit("/avatar")
        .await
        .attach("avatar", fixture("avatar.png"))
        .fill("caption", "My face")
        .press("Save avatar")
        .assert_see_in("[role=status]", "My face saved: avatar.png")
        .await;
}

#[laravel::test]
async fn the_stored_file_has_the_uploaded_bytes(app: Application) {
    let (public, _local) = disks();

    app.visit("/avatar")
        .await
        .attach("avatar", fixture("avatar.png"))
        .press("Save avatar")
        .assert_visible("#current")
        .await;

    let expected = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/avatar.png")).unwrap();
    public.assert_contents("avatars/current.png", expected).await;
}

#[laravel::test]
async fn the_avatar_survives_a_reload(app: Application) {
    let _disks = disks();

    app.visit("/avatar")
        .await
        .attach("avatar", fixture("avatar.png"))
        .press("Save avatar")
        .refresh()
        .assert_visible("#current")
        .assert_dont_see("Avatar saved")
        .await;
}

#[laravel::test]
async fn the_stored_image_downloads_from_its_url(app: Application) {
    let _disks = disks();

    let page = app
        .visit("/avatar")
        .await
        .attach("avatar", fixture("photo.jpg"))
        .press("Save avatar")
        .assert_visible("#current")
        .await;
    let response = page
        .script("fetch(document.getElementById('current').src).then(async (r) => [r.status, r.headers.get('content-type'), (await r.arrayBuffer()).byteLength])")
        .await;

    assert_eq!(response, json!([200, "image/jpeg", 859]));
}

#[laravel::test]
async fn uploading_again_replaces_the_avatar(app: Application) {
    let _disks = disks();

    app.visit("/avatar")
        .await
        .attach("avatar", fixture("avatar.png"))
        .press("Save avatar")
        .assert_see_in("#current-name", "avatar.png")
        .attach("avatar", fixture("anim.gif"))
        .press("Save avatar")
        .assert_see_in("#current-name", "anim.gif")
        .assert_attribute_contains("#current", "src", "current.gif")
        .assert_count("#current", 1)
        .await;
}

#[laravel::test]
async fn removing_the_avatar_deletes_the_file(app: Application) {
    let (public, _local) = disks();

    app.visit("/avatar")
        .await
        .attach("avatar", fixture("avatar.png"))
        .press("Save avatar")
        .press("Remove avatar")
        .assert_see_in("[role=status]", "Avatar removed.")
        .assert_see("No avatar yet")
        .assert_not_present("#current")
        .await;

    public.assert_missing("avatars/current.png").await;
}

/// A file the rules refuse stays off the disk and shows the error.
async fn rejects(app: Application, file: &str, message: &str) {
    let (public, _local) = disks();

    app.visit("/avatar")
        .await
        .attach("avatar", fixture(file))
        .press("Save avatar")
        .assert_path_is("/avatar")
        .assert_see_in("#avatar-error", message)
        .assert_see("No avatar yet")
        .assert_see_in("#chosen", "No file chosen")
        .await;

    public.assert_missing("avatars/current.png").await;
}

cases!(rejects {
    a_text_file_is_not_an_image: ("notes.txt", "must be an image"),
    a_text_file_named_png_is_not_an_image: ("fake.png", "must be an image"),
    a_pdf_is_not_an_image: ("report.pdf", "must be an image"),
    an_svg_is_not_an_image: ("script.svg", "must be an image"),
    an_image_over_two_hundred_kilobytes_is_too_big: ("big.png", "200 kilobytes"),
});

#[laravel::test]
async fn submitting_without_a_file_is_rejected(app: Application) {
    let _disks = disks();
    let page = app.visit("/avatar").await;
    page.script("document.getElementById('save').disabled = false").await;

    page.press("Save avatar")
        .assert_see_in("#avatar-error", "The avatar field is required.")
        .await;
}

#[laravel::test]
async fn a_rejected_upload_keeps_the_caption(app: Application) {
    let _disks = disks();

    app.visit("/avatar")
        .await
        .attach("avatar", fixture("notes.txt"))
        .fill("caption", "Kept caption")
        .press("Save avatar")
        .assert_present("#avatar-error")
        .assert_value("caption", "Kept caption")
        .await;
}

#[laravel::test]
async fn a_long_caption_is_rejected(app: Application) {
    let _disks = disks();

    app.visit("/avatar")
        .await
        .attach("avatar", fixture("avatar.png"))
        .fill("caption", &"c".repeat(41))
        .press("Save avatar")
        .assert_see_in("#caption-error", "greater than 40 characters")
        .await;
}

#[laravel::test]
async fn a_rejected_upload_keeps_the_previous_avatar(app: Application) {
    let _disks = disks();

    app.visit("/avatar")
        .await
        .attach("avatar", fixture("avatar.png"))
        .press("Save avatar")
        .attach("avatar", fixture("notes.txt"))
        .press("Save avatar")
        .assert_present("#avatar-error")
        .assert_see_in("#current-name", "avatar.png")
        .assert_visible("#current")
        .await;
}


/// The picker reports the chosen file's name and size before anything uploads.
async fn reports_choice(app: Application, file: &str, size: u64) {
    let _disks = disks();

    app.visit("/avatar")
        .await
        .attach("avatar", fixture(file))
        .assert_see_in("#chosen", &format!("{file} ({size} bytes)"))
        .assert_button_enabled("Save avatar")
        .await;
}

cases!(reports_choice {
    choosing_the_png: ("avatar.png", 316),
    choosing_the_jpeg: ("photo.jpg", 859),
    choosing_the_gif: ("anim.gif", 71),
    choosing_a_text_file: ("notes.txt", 15),
    choosing_a_pdf: ("report.pdf", 45),
    choosing_the_large_png: ("big.png", 212760),
});

#[laravel::test]
async fn a_text_file_shows_no_preview(app: Application) {
    let _disks = disks();

    app.visit("/avatar")
        .await
        .attach("avatar", fixture("notes.txt"))
        .assert_missing("#preview")
        .await;
}

/// Captions of every shape go into the status message.
async fn captions(app: Application, caption: &str) {
    let _disks = disks();

    app.visit("/avatar")
        .await
        .attach("avatar", fixture("anim.gif"))
        .fill("caption", caption)
        .press("Save avatar")
        .assert_see_in("[role=status]", &format!("{caption} saved: anim.gif"))
        .await;
}

cases!(captions {
    a_plain_caption: ("Holiday"),
    an_accented_caption: ("Été à Lisbonne"),
    a_cjk_caption: ("東京の写真"),
    an_emoji_caption: ("Party 🎉"),
    a_caption_with_markup: ("<i>tilted</i>"),
    a_forty_character_caption: (&"c".repeat(40)),
});

/// Replacing one image with another stores the new one under its own extension.
async fn replaces(app: Application, first: &str, second: &str, extension: &str) {
    let (public, _local) = disks();

    app.visit("/avatar")
        .await
        .attach("avatar", fixture(first))
        .press("Save avatar")
        .attach("avatar", fixture(second))
        .press("Save avatar")
        .assert_see_in("#current-name", second)
        .assert_attribute_contains("#current", "src", &format!("current.{extension}"))
        .await;

    public.assert_exists(&format!("avatars/current.{extension}")).await;
}

cases!(replaces {
    a_png_replaced_by_a_jpeg: ("avatar.png", "photo.jpg", "jpg"),
    a_jpeg_replaced_by_a_png: ("photo.jpg", "avatar.png", "png"),
    a_gif_replaced_by_a_jpeg: ("anim.gif", "photo.jpg", "jpg"),
    a_png_replaced_by_another_png: ("avatar.png", "Taylor's photo.PNG", "png"),
});

#[laravel::test]
async fn each_test_gets_an_empty_disk(app: Application) {
    let (public, _local) = disks();

    public.assert_missing("avatars/current.png").await;
    app.visit("/avatar").await.assert_see("No avatar yet").await;
}

#[laravel::test]
async fn removing_without_an_avatar_still_succeeds(app: Application) {
    let _disks = disks();

    app.visit("/avatar")
        .await
        .attach("avatar", fixture("avatar.png"))
        .press("Save avatar")
        .press("Remove avatar")
        .assert_see("No avatar yet")
        .assert_not_present("#current")
        .await;
}

/// A refused file keeps the caption and leaves the disk empty.
async fn refused_keeps_caption(app: Application, file: &str) {
    let (public, _local) = disks();

    app.visit("/avatar")
        .await
        .attach("avatar", fixture(file))
        .fill("caption", "Still here")
        .press("Save avatar")
        .assert_present("#avatar-error")
        .assert_value("caption", "Still here")
        .assert_button_disabled("Save avatar")
        .await;

    public.assert_missing("avatars/current.png").await;
}

cases!(refused_keeps_caption {
    a_refused_text_file_keeps_the_caption: ("notes.txt"),
    a_refused_pdf_keeps_the_caption: ("report.pdf"),
    a_refused_svg_keeps_the_caption: ("script.svg"),
    a_refused_large_image_keeps_the_caption: ("big.png"),
    a_refused_csv_keeps_the_caption: ("contacts.csv"),
});
