/*
 * Omnis Switch-Style Multi-User & Guest Profiles
 *
 * Gives every person on a shared PC / living-room setup their own isolated:
 *   - Battery saves & save states directory (Main uses `saves/` for 100% backwards compat;
 *     additional profiles use `saves_profiles/<id>/`)
 *   - Per-profile frontend storage namespace (favorites, playtime, ratings, controller maps, RA)
 */
use crate::core_manager;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Clone, Serialize, Deserialize)]
pub struct UserProfile {
    pub id: String,
    pub name: String,
    pub color: String,
    pub avatar: String, // emoji or monogram
}

#[derive(Clone, Serialize, Deserialize)]
pub struct ProfileStore {
    pub active_id: String,
    pub profiles: Vec<UserProfile>,
}

impl Default for ProfileStore {
    fn default() -> Self {
        Self {
            active_id: "main".into(),
            profiles: vec![
                UserProfile { id: "main".into(), name: "Main Player".into(), color: "#dc143c".into(), avatar: "M".into() },
                UserProfile { id: "guest".into(), name: "Guest".into(), color: "#4f86f7".into(), avatar: "G".into() },
            ],
        }
    }
}

fn store_path() -> PathBuf {
    core_manager::app_data_root().join("profiles.json")
}

pub fn load_store() -> ProfileStore {
    let mut st: ProfileStore = fs::read_to_string(store_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    if st.profiles.is_empty() {
        st = ProfileStore::default();
    }
    if !st.profiles.iter().any(|p| p.id == st.active_id) {
        st.active_id = st.profiles[0].id.clone();
    }
    core_manager::set_active_profile_id(&st.active_id);
    st
}

fn save_store(st: &ProfileStore) -> Result<(), String> {
    let s = serde_json::to_string_pretty(st).map_err(|e| e.to_string())?;
    fs::write(store_path(), s).map_err(|e| e.to_string())
}

pub fn set_active(id: &str) -> Result<ProfileStore, String> {
    let mut st = load_store();
    if !st.profiles.iter().any(|p| p.id == id) {
        return Err("profile not found".into());
    }
    st.active_id = id.to_string();
    core_manager::set_active_profile_id(id);
    save_store(&st)?;
    Ok(st)
}

pub fn create_profile(name: &str, color: &str) -> Result<ProfileStore, String> {
    let clean = name.trim();
    if clean.is_empty() {
        return Err("enter a profile name".into());
    }
    let mut st = load_store();
    let slug: String = clean
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .take(18)
        .collect();
    let id = format!(
        "{}_{}",
        if slug.is_empty() { "p".into() } else { slug },
        st.profiles.len() + 1
    );
    let avatar = clean.chars().next().unwrap_or('P').to_uppercase().to_string();
    st.profiles.push(UserProfile {
        id: id.clone(),
        name: clean.to_string(),
        color: if color.trim().is_empty() { "#dc143c".into() } else { color.trim().to_string() },
        avatar,
    });
    st.active_id = id.clone();
    core_manager::set_active_profile_id(&id);
    save_store(&st)?;
    Ok(st)
}

pub fn delete_profile(id: &str) -> Result<ProfileStore, String> {
    if id == "main" {
        return Err("cannot delete Main Player profile".into());
    }
    let mut st = load_store();
    st.profiles.retain(|p| p.id != id);
    if st.active_id == id {
        st.active_id = "main".into();
        core_manager::set_active_profile_id("main");
    }
    save_store(&st)?;
    Ok(st)
}
