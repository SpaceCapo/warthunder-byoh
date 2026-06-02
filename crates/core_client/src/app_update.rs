//! Application auto-update check.
//!
//! Queries the GitHub Releases API for the latest release of the overlay
//! application itself and returns the release tag + release page URL when a
//! newer version is available.
//!
//! This module only *checks* for updates — it never modifies the running
//! binary.  When an update is found the UI shows a button that opens the
//! GitHub releases page in the user's browser so they can download and install
//! the new version manually.

const RELEASES_API: &str =
    "https://api.github.com/repos/SpaceCapo/warthunder-byoh/releases/latest";

// ── Version parsing ───────────────────────────────────────────────────────────

/// Parse a semver-ish tag (`v1.2.3` or `1.2.3`) into a comparable tuple.
fn parse_semver(s: &str) -> Option<(u32, u32, u32)> {
    let s = s.trim().trim_start_matches('v');
    let p: Vec<u32> = s.split('.').filter_map(|x| x.parse().ok()).collect();
    match p.as_slice() {
        [a, b, c, ..] => Some((*a, *b, *c)),
        [a, b]        => Some((*a, *b, 0)),
        [a]           => Some((*a, 0, 0)),
        _             => None,
    }
}

// ── Public entry point ────────────────────────────────────────────────────────

/// Check whether a newer application release is available on GitHub **without**
/// making any local changes.
///
/// Returns `Some((remote_tag, html_url))` when a newer version is available,
/// `None` when already up to date or on any network/parse error.
///
/// Call this on a background thread — it makes a blocking HTTP request.
pub fn check_app_update_available(local_version: &str) -> Option<(String, String)> {
    eprintln!("[app_update] local_version: {}", local_version);

    let http = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .user_agent(concat!("warthunder-byoh/", env!("CARGO_PKG_VERSION")))
        .build()
        .ok()?;

    let resp = match http.get(RELEASES_API).send() {
        Ok(r) => r,
        Err(e) => { eprintln!("[app_update] API request failed: {e}"); return None; }
    };

    let json: serde_json::Value = match resp.json() {
        Ok(j) => j,
        Err(e) => { eprintln!("[app_update] API response parse error: {e}"); return None; }
    };

    let remote_tag = json["tag_name"].as_str()?.to_string();
    let html_url   = json["html_url"].as_str()?.to_string();

    // Compare versions — only report if the remote is strictly newer.
    if let (Some(local), Some(remote)) = (parse_semver(local_version), parse_semver(&remote_tag)) {
        if remote <= local {
            eprintln!("[app_update] app is up to date ({local_version})");
            return None;
        }
    }

    eprintln!("[app_update] update available: {local_version} -> {remote_tag}");
    Some((remote_tag, html_url))
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::parse_semver;

    #[test]
    fn parse_strips_v_prefix() {
        assert_eq!(parse_semver("v1.2.3"), Some((1, 2, 3)));
        assert_eq!(parse_semver("1.2.3"),  Some((1, 2, 3)));
    }

    #[test]
    fn parse_two_part() {
        assert_eq!(parse_semver("1.2"), Some((1, 2, 0)));
    }

    #[test]
    fn parse_comparison() {
        let old = parse_semver("0.1.0").unwrap();
        let new = parse_semver("0.2.0").unwrap();
        assert!(new > old);
    }

    #[test]
    fn parse_equal() {
        let a = parse_semver("0.1.0").unwrap();
        let b = parse_semver("v0.1.0").unwrap();
        assert_eq!(a, b);
    }

    #[test]
    fn parse_bad_input() {
        assert_eq!(parse_semver("not-a-version"), None);
    }
}
