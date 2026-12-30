//! Tab order, and the tabs remembered between starts.
use std::path::Path;

use serde::{Deserialize, Serialize};

pub fn neighbor(index: usize, step: isize, count: usize) -> usize {
    (index as isize + step).rem_euclid(count as isize) as usize
}

pub fn index_after_close(active: usize, closed: usize, remaining: usize) -> usize {
    if closed < active { active - 1 } else { active.min(remaining.saturating_sub(1)) }
}

/// A dragged tab lands after every other tab whose center it has passed.
pub fn drop_index(other_centers: impl Iterator<Item = f64>, pointer: f64) -> usize {
    other_centers.filter(|center| *center < pointer).count()
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct SavedTab {
    pub profile: String,
    #[serde(default)]
    pub name: String,
    pub cwd: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct SavedWindow {
    pub tabs: Vec<SavedTab>,
    #[serde(default)]
    pub active: usize,
}

pub fn load(file: &Path, profiles: &[String]) -> Option<SavedWindow> {
    let mut saved: SavedWindow = serde_json::from_slice(&std::fs::read(file).ok()?).ok()?;
    saved.tabs.retain(|tab| profiles.contains(&tab.profile));
    saved.active = saved.active.min(saved.tabs.len().checked_sub(1)?);
    Some(saved)
}

/// Adds the requested tab to the restored ones, or selects it when it is already there.
pub fn with_requested(mut saved: SavedWindow, wanted: SavedTab) -> SavedWindow {
    let same = |tab: &SavedTab| tab.profile == wanted.profile && tab.cwd.eq_ignore_ascii_case(&wanted.cwd);
    saved.active = saved.tabs.iter().position(same).unwrap_or_else(|| {
        saved.tabs.push(wanted);
        saved.tabs.len() - 1
    });
    saved
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tab(profile: &str, cwd: &str) -> SavedTab {
        SavedTab { profile: profile.into(), name: String::new(), cwd: cwd.into() }
    }

    #[test]
    fn closing_keeps_the_selected_tab_or_moves_to_a_neighbor() {
        assert_eq!(index_after_close(2, 0, 2), 1);
        assert_eq!(index_after_close(1, 1, 2), 1);
        assert_eq!(index_after_close(2, 2, 2), 1);
        assert_eq!(neighbor(0, -1, 3), 2);
        assert_eq!(neighbor(2, 1, 3), 0);
    }

    #[test]
    fn a_dragged_tab_lands_after_every_tab_whose_center_it_passed() {
        let centers = [50.0, 150.0, 250.0];
        assert_eq!(drop_index(centers.into_iter(), 160.0), 2);
        assert_eq!(drop_index(centers.into_iter(), 10.0), 0);
    }

    #[test]
    fn saved_tabs_come_back_without_unknown_profiles() {
        let file = std::env::temp_dir().join(format!("tweakterm-test-{}.json", std::process::id()));
        let saved = SavedWindow { tabs: vec![tab("pwsh", "C:\\a"), tab("gone", "C:\\b")], active: 1 };
        std::fs::write(&file, serde_json::to_vec(&saved).unwrap()).unwrap();
        let loaded = load(&file, &["pwsh".into()]);
        std::fs::write(&file, "{ bad").unwrap();
        let broken = load(&file, &["pwsh".into()]);
        std::fs::remove_file(&file).unwrap();
        assert_eq!(loaded, Some(SavedWindow { tabs: vec![tab("pwsh", "C:\\a")], active: 0 }));
        assert_eq!(broken, None);
    }

    #[test]
    fn a_requested_tab_is_added_once() {
        let saved = SavedWindow { tabs: vec![tab("pwsh", "C:\\Work")], active: 0 };
        assert_eq!(with_requested(saved.clone(), tab("pwsh", "c:\\work")), saved);
        let added = with_requested(saved, tab("cmd", "C:\\Work"));
        assert_eq!((added.tabs.len(), added.active), (2, 1));
    }
}
