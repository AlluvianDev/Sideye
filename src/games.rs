use crate::layout::Profile;

// The first configured profile with a running game wins, independent of focus.
pub fn detect(profiles: &[Profile], names: &[String]) -> Option<usize> {
    profiles.iter().position(|p| {
        p.game
            .as_deref()
            .is_some_and(|g| names.iter().any(|n| normalize(n) == normalize(g)))
    })
}
pub fn normalize(s: &str) -> String {
    s.trim().to_lowercase().trim_end_matches(".exe").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::Settings;
    #[test]
    fn games_use_exact_names_and_profile_priority() {
        let mut p = Settings::default().profiles;
        p[1].game = Some("Deadlock".into());
        p[2].game = Some("League of Legends.exe".into());
        assert_eq!(detect(&p, &["DeadlockHelper.exe".into()]), None);
        assert_eq!(
            detect(&p, &["deadlock.exe".into(), "League of Legends".into()]),
            Some(1)
        );
        assert_eq!(detect(&p, &["League of Legends".into()]), Some(2));
        assert_eq!(detect(&p, &[]), None);
    }
}
