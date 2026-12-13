use super::*;
use ring::{
    rand::SystemRandom,
    signature::{ECDSA_P256_SHA256_FIXED_SIGNING, EcdsaKeyPair, KeyPair},
};
const NEXT: &str = "9.8.7";
#[test]
fn windows_signing_key_matches_compiled_verifier() {
    let proof = "96B364A5CE353FC63FCC05ACAC372714C385B7F76DC268A761E0E19C1B4062DC47760D94685EAAFDA39B7AC187A52B9ADD35557198B7B96006BBC9EBAA0F6D86";
    let sig: Vec<u8> = (0..proof.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&proof[i..i + 2], 16).unwrap())
        .collect();
    signature::UnparsedPublicKey::new(&signature::ECDSA_P256_SHA256_FIXED, public_key())
        .verify(b"AttackShark X11 updater signing test", &sig)
        .unwrap();
}
fn fixture() -> serde_json::Value {
    serde_json::json!({"tag_name":"v9.8.7","draft":false,"prerelease":false,"body":"# Title\n\nImproved wireless recovery.","assets":[
        {"name":EXE,"size":3,"digest":format!("sha256:{}",hash(b"new"))},{"name":SIG,"size":64}]})
}
fn offer() -> Offer {
    parse(fixture().to_string().as_bytes()).unwrap().unwrap()
}

#[test]
fn release_filter_rejects_unsigned_invalid_or_unsafe_metadata() {
    let good = offer();
    assert_eq!(good.version, NEXT);
    assert_eq!(good.summary, "Improved wireless recovery.");
    assert!(good.notes().ends_with("/releases/tag/v9.8.7"));
    assert!(
        good.asset(EXE)
            .ends_with("/releases/download/v9.8.7/attackshark-x11-windows.exe")
    );
    for tag in ["v1.0.1", &format!("v{VERSION}")] {
        let mut v = fixture();
        v["tag_name"] = tag.into();
        v["assets"] = serde_json::json!([]);
        assert!(parse(v.to_string().as_bytes()).unwrap().is_none());
    }
    for (key, bad) in [
        ("draft", true.into()),
        ("prerelease", true.into()),
        ("tag_name", "v2.0.0-beta".into()),
        ("tag_name", "v../../evil".into()),
        ("assets", serde_json::json!([])),
    ] {
        let mut v = fixture();
        v[key] = bad;
        assert!(parse(v.to_string().as_bytes()).is_err());
    }
    let mut v = fixture();
    v["assets"][0]["size"] = (MAX_BYTES + 1).into();
    assert!(parse(v.to_string().as_bytes()).is_err());
    let mut v = fixture();
    v["assets"][0]["digest"] = "sha256:bad".into();
    assert!(parse(v.to_string().as_bytes()).is_err());
}
#[test]
fn signed_update_binds_digest_version_and_publisher() {
    let rng = SystemRandom::new();
    let alg = &ECDSA_P256_SHA256_FIXED_SIGNING;
    let generated = EcdsaKeyPair::generate_pkcs8(alg, &rng).unwrap();
    let pair = EcdsaKeyPair::from_pkcs8(alg, generated.as_ref(), &rng).unwrap();
    let key = pair.public_key().as_ref();
    let mut offer = offer();
    let signature = pair
        .sign(&rng, signed_message(NEXT, &offer.sha).as_bytes())
        .unwrap();
    let sig = signature.as_ref();
    verify(key, &offer, b"new", sig).unwrap();
    assert!(verify(&public_key(), &offer, b"new", sig).is_err());
    assert!(verify(key, &offer, b"bad", sig).is_err());
    assert!(verify(key, &offer, b"new", &sig[..63]).is_err());
    offer.version = "9.8.8".into();
    assert!(verify(key, &offer, b"new", sig).is_err());
    offer.version = "1.0.0".into();
    assert!(verify(key, &offer, b"new", sig).is_err());
}

#[test]
fn schedule_and_cancel_leave_the_release_and_user_files_intact() {
    let mut u = Updates::default();
    let now = Instant::now();
    assert!(u.due(true, now));
    assert!(!u.due(false, now));
    u.next = Some(now + Duration::from_secs(86400));
    assert!(!u.due(true, now + Duration::from_secs(86399)));
    assert!(u.due(true, now + Duration::from_secs(86400)));
    let root = tempfile::tempdir().unwrap();
    let settings = root.path().join("settings.json");
    fs::write(&settings, b"existing").unwrap();
    let dir = tempfile::tempdir_in(root.path()).unwrap();
    let path = dir.path().to_owned();
    let (tx, rx) = mpsc::channel();
    u.rx = Some(Arc::new(Mutex::new(rx)));
    u.progress = Some(100);
    u.offer = Some(offer());
    tx.send(Event::Ready(dir)).unwrap();
    u.poll(true, None);
    assert!(u.ready() && !u.due(true, now + Duration::from_secs(86400)));
    u.cancel();
    assert!(!u.ready() && !u.busy() && u.offer.is_some());
    assert!(!path.exists());
    assert_eq!(fs::read(settings).unwrap(), b"existing");
}
#[test]
fn automatic_checks_respect_skip_and_manual_checks_override_it() {
    let mut u = Updates::default();
    for (manual, skip, notify, shown) in [
        (false, Some(NEXT), false, false),
        (true, Some(NEXT), false, true),
        (false, None, true, true),
    ] {
        u.manual = manual;
        let (tx, rx) = mpsc::channel();
        u.rx = Some(Arc::new(Mutex::new(rx)));
        tx.send(Event::Checked(Some(offer()))).unwrap();
        assert_eq!(u.poll(true, skip), notify);
        assert_eq!(u.offer.is_some(), shown);
        if shown {
            assert_eq!(u.skip().as_deref(), Some(NEXT));
        }
    }
    let (tx, rx) = mpsc::channel();
    u.rx = Some(Arc::new(Mutex::new(rx)));
    tx.send(Event::Progress(61)).unwrap();
    u.poll(false, None);
    assert_eq!(u.progress, Some(61));
    tx.send(Event::Error("network unavailable".into())).unwrap();
    u.poll(false, None);
    assert!(!u.busy() && !u.ready() && u.error.is_some());
}

#[test]
fn installation_rolls_back_on_startup_failure_and_never_edits_settings() {
    use crate::profiles::Store;
    let root = tempfile::tempdir().unwrap();
    let target = root.path().join("renamed app.exe");
    let data = root.path().join("settings.json");
    let mut store = Store::default();
    store
        .profiles
        .insert("Custom office".into(), store.config.clone());
    store.config.macros.push(crate::protocol::Macro {
        name: "Keep me".into(),
        ..Default::default()
    });
    store.tray_colors[0] = 0x112233;
    store.save_to(&data).unwrap();
    let raw = fs::read(&data).unwrap();
    Store::backup_file(&data).unwrap();
    let backup = fs::read_dir(root.path().join("backups"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    assert_eq!(fs::read(backup).unwrap(), raw);
    for fail in [true, false] {
        let stage = tempfile::tempdir_in(root.path()).unwrap();
        fs::write(&target, b"previous").unwrap();
        let result = install::replace(&target, stage.path(), b"updated", || {
            assert_eq!(fs::read(&target)?, b"updated");
            ensure!(!fail, "simulated startup failure");
            Ok(())
        });
        assert_eq!(result.is_err(), fail);
        assert_eq!(
            fs::read(&target).unwrap(),
            if fail {
                b"previous".as_slice()
            } else {
                b"updated".as_slice()
            }
        );
        assert_eq!(fs::read(&data).unwrap(), raw);
        let restored = Store::load_from(&data).unwrap();
        assert_eq!(restored.config, store.config);
        assert_eq!(restored.profiles, store.profiles);
        assert_eq!(restored.tray_colors, store.tray_colors);
    }
    fs::write(&data, b"unreadable settings").unwrap();
    assert!(Store::backup_file(&data).is_err());
    assert_eq!(fs::read(&data).unwrap(), b"unreadable settings");
}

#[test]
fn interrupted_backup_does_not_overwrite_executable() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("app.exe");
    fs::write(&target, b"old").unwrap();
    fs::write(dir.path().join("previous.exe"), b"existing").unwrap();
    assert!(install::replace(&target, dir.path(), b"new", || panic!("should not start")).is_err());
    assert_eq!(fs::read(&target).unwrap(), b"old");
    assert_eq!(
        fs::read(dir.path().join("previous.exe")).unwrap(),
        b"existing"
    );
}
