// SPDX-License-Identifier: GPL-3.0-only
use super::Source;

/// Case-insensitive AUMID match; separators are dropped so `youtube-music` and `YouTube Music` both hit.
pub fn source_of(aumid: &str) -> Option<Source> {
    let id: String = aumid.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_ascii_lowercase();
    [
        ("spotify", Source::Spotify),
        ("deezer", Source::Deezer),
        ("applemusic", Source::AppleMusic),
        ("youtubemusic", Source::YouTubeMusic),
    ]
    .into_iter()
    .find_map(|(key, source)| id.contains(key).then_some(source))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allowed_players_map_to_their_source() {
        let cases = [
            ("Spotify.exe", Source::Spotify),
            ("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify", Source::Spotify),
            ("AppleInc.AppleMusicWin_nzyj5cx40ttqa!App", Source::AppleMusic),
            ("Deezer.62021768415AF_q7m17pa7q8kj0!Deezer.Music", Source::Deezer),
            ("com.deezer.deezer-desktop", Source::Deezer),
            ("com.github.th-ch.youtube-music", Source::YouTubeMusic),
            ("YouTube Music.exe", Source::YouTubeMusic),
        ];
        for (aumid, source) in cases {
            assert_eq!(source_of(aumid), Some(source), "{aumid}");
        }
    }

    #[test]
    fn other_players_are_ignored() {
        for aumid in ["chrome.exe", "MSEdge", "Microsoft.ZuneMusic_8wekyb3d8bbwe!Microsoft.ZuneMusic", ""] {
            assert_eq!(source_of(aumid), None, "{aumid}");
        }
    }
}
