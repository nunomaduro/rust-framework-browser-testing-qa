//! Pages that the browser may keep: the changelog with an `ETag`, the price lists with
//! `Cache-Control` and `Expires`, cookies with a lifetime, and the podcast's audio file.

use std::path::PathBuf;

use laravel::container::Inject;
use laravel::cookie::Cookie;
use laravel::http::File;
use laravel::prelude::*;
use laravel::view::View;

use crate::Portal;

/// The same HTML every time, so its `ETag` matches on the next request.
pub async fn changelog() -> View {
    view("changelog", ())
}

fn price_list(portal: &Portal, path: &str, kind: &str) -> View {
    // Each answer says how many times the server built the page, so a copy from the cache shows an old number...
    let served = portal.seen(path).len() + 1;

    view("pricing", data! { kind, served })
}

pub async fn pricing(portal: Inject<Portal>) -> View {
    price_list(&portal, "/pricing", "current")
}

pub async fn live_pricing(portal: Inject<Portal>) -> View {
    price_list(&portal, "/pricing/live", "live")
}

/// Fresh for an hour by the application's clock, which a test can move.
pub async fn archived_pricing(portal: Inject<Portal>) -> View {
    let expires = laravel::now()
        .plus(1.hours())
        .strftime("%a, %d %b %Y %H:%M:%S GMT")
        .to_string();

    price_list(&portal, "/pricing/archive", "archived").with_header("expires", expires)
}

pub async fn preferences(request: Request) -> View {
    view(
        "preferences",
        data! {
            theme => request.cookie("theme").unwrap_or_else(|| "light".to_owned()),
            banner => request.cookie("banner").unwrap_or_else(|| "shown".to_owned()),
            today => laravel::time::today().to_string(),
        },
    )
}

/// The theme lasts 30 days from when the browser gets it. The banner stays away until a date that
/// the application works out from its own clock.
pub async fn save_preferences() -> Redirect {
    Redirect::to("/preferences")
        .with_cookie(Cookie::new("theme", "dark").max_age(30.days()))
        .with_cookie(Cookie::new("banner", "dismissed").expires(laravel::now().plus(7.days()).timestamp()))
}

const SAMPLE_RATE: u32 = 44_100;
pub const EPISODE_SECONDS: u32 = 120;

/// Build the episode once, as a job that renders audio would, and serve the file.
pub async fn episode() -> laravel::Result<File> {
    let path = episode_path();
    if !path.exists() {
        // Write under another name first, so no request reads half a file...
        let draft = path.with_extension(format!("{}.tmp", laravel::str::random(8)));
        std::fs::create_dir_all(path.parent().or_abort(500)?)?;
        std::fs::write(&draft, wav())?;
        std::fs::rename(&draft, &path)?;
    }

    Ok(File::new(path))
}

fn episode_path() -> PathBuf {
    std::env::temp_dir()
        .join("beacon-podcast")
        .join(format!("episode-12-{EPISODE_SECONDS}s.wav"))
}

/// A 440 Hz tone: 8-bit mono PCM behind the 44-byte header.
fn wav() -> Vec<u8> {
    let samples = SAMPLE_RATE * EPISODE_SECONDS;
    let mut file = Vec::with_capacity(44 + samples as usize);
    file.extend_from_slice(b"RIFF");
    file.extend_from_slice(&(36 + samples).to_le_bytes());
    file.extend_from_slice(b"WAVEfmt ");
    file.extend_from_slice(&16u32.to_le_bytes());
    file.extend_from_slice(&1u16.to_le_bytes());
    file.extend_from_slice(&1u16.to_le_bytes());
    file.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    file.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    file.extend_from_slice(&1u16.to_le_bytes());
    file.extend_from_slice(&8u16.to_le_bytes());
    file.extend_from_slice(b"data");
    file.extend_from_slice(&samples.to_le_bytes());
    file.extend((0..samples).map(|sample| {
        let phase = f64::from(sample) * 440.0 * std::f64::consts::TAU / f64::from(SAMPLE_RATE);

        (128.0 + 60.0 * phase.sin()) as u8
    }));

    file
}
