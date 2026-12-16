//! `session::ensure_default_session`: the shell needs a profile session once the vault is
//! open, otherwise every permission check fails and the navigation is empty.
#![cfg(feature = "mod-profiles")]

use caf_core::error::{CafError, VaultError};
use caf_core::profiles::{self, ProfileInput};
use caf_core::session::{self, Session};
use caf_core::vault;
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

// The data dir, the vault key and the session are process-wide: run these one at a time.
static TEST_LOCK: Mutex<()> = Mutex::new(());

struct TestEnv {
    dir: PathBuf,
    _guard: std::sync::MutexGuard<'static, ()>,
}

impl TestEnv {
    fn new(label: &str) -> Self {
        let guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        vault::lock();
        let _ = session::clear_current_session();
        let dir = std::env::temp_dir().join(format!("caf_sess_{label}_{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).expect("create test dir");
        #[allow(clippy::disallowed_methods)]
        unsafe {
            std::env::set_var("CAF_DATA_DIR", &dir);
        }
        Self { dir, _guard: guard }
    }

    /// Opens a brand-new vault the same way the app does with `lock_screen = false`.
    fn open_vault(&self) {
        assert!(vault::unlock_with_device_key().expect("open vault"));
    }
}

impl Drop for TestEnv {
    fn drop(&mut self) {
        vault::lock();
        let _ = session::clear_current_session();
        let _ = fs::remove_dir_all(&self.dir);
        #[allow(clippy::disallowed_methods)]
        unsafe {
            std::env::remove_var("CAF_DATA_DIR");
        }
    }
}

fn profile(name: &str, pin: Option<&str>) -> ProfileInput {
    ProfileInput {
        id: None,
        name: name.into(),
        role: "member".into(),
        avatar: None,
        pin: pin.map(str::to_string),
    }
}

#[test]
fn refuses_while_the_vault_is_locked() {
    let _env = TestEnv::new("locked");
    let err = session::ensure_default_session().expect_err("locked vault must not get a session");
    assert!(
        matches!(err, CafError::Vault(VaultError::Locked)),
        "{err:?}"
    );
    assert!(session::session_info().is_err(), "no session may exist");
}

#[test]
fn first_run_creates_an_owner_profile_with_full_permissions() {
    let env = TestEnv::new("first_run");
    env.open_vault();
    assert!(session::session_permissions().unwrap().is_empty());

    let info = session::ensure_default_session()
        .expect("ensure")
        .expect("a session must start");
    assert_eq!(info.display_name, session::DEFAULT_PROFILE_NAME);
    assert_eq!(info.role_key, caf_core::rbac::SUPER_ROLE_KEY);
    assert!(info.permissions.iter().any(|p| p == "*"));

    assert_eq!(profiles::list_profiles().unwrap().len(), 1);
    assert!(
        session::session_permissions()
            .unwrap()
            .contains(&"*".to_string())
    );
    assert!(session::session_info().is_ok());
}

#[test]
fn is_idempotent_and_reuses_the_same_profile_after_a_lock() {
    let env = TestEnv::new("idempotent");
    env.open_vault();

    let first = session::ensure_default_session().unwrap().unwrap();
    let again = session::ensure_default_session().unwrap().unwrap();
    assert_eq!(first.profile_id, again.profile_id);

    session::profile_lock().unwrap();
    let after_lock = session::ensure_default_session().unwrap().unwrap();
    assert_eq!(first.profile_id, after_lock.profile_id);
    assert_eq!(
        profiles::list_profiles().unwrap().len(),
        1,
        "no duplicate profile"
    );
}

#[test]
fn concurrent_first_run_creates_exactly_one_profile() {
    let env = TestEnv::new("concurrent");
    env.open_vault();

    let handles: Vec<_> = (0..6)
        .map(|_| std::thread::spawn(session::ensure_default_session))
        .collect();
    let mut ids = Vec::new();
    for h in handles {
        ids.push(h.join().unwrap().unwrap().unwrap().profile_id);
    }
    ids.dedup();
    assert_eq!(ids.len(), 1, "all callers must share one profile");
    assert_eq!(profiles::list_profiles().unwrap().len(), 1);
}

#[test]
fn never_skips_a_pin() {
    let env = TestEnv::new("pin_only");
    env.open_vault();
    profiles::save_profile(profile("Guarded", Some("123456"))).unwrap();

    assert!(session::ensure_default_session().unwrap().is_none());
    assert!(
        session::session_info().is_err(),
        "a PIN profile must stay locked"
    );
}

#[test]
fn prefers_a_profile_without_a_pin() {
    let env = TestEnv::new("mixed");
    env.open_vault();
    profiles::save_profile(profile("Guarded", Some("123456"))).unwrap();
    session::set_current_session(Session::new("setup", caf_core::rbac::SUPER_ROLE_KEY)).unwrap();
    let open = profiles::save_profile(profile("Open", None)).unwrap();
    session::profile_lock().unwrap();

    let info = session::ensure_default_session().unwrap().unwrap();
    assert_eq!(info.profile_id, open.id);
    assert_eq!(info.role_key, "member");
    assert!(
        !info.permissions.iter().any(|p| p == "*"),
        "member must not get full access"
    );
}
