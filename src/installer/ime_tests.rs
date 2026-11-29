use super::*;

fn ime(subdir: &str) -> ImeInfo {
    ImeInfo {
        clsid: "{C}".into(),
        profile_guid: "{P}".into(),
        lang_id: "0804".into(),
        dll_x64: "fwd.dll".into(),
        dll_x86: "fwd_x86.dll".into(),
        dll_companions: vec!["impl_arm64.dll".into(), "impl_x64.dll".into()],
        sweep_residue: false,
        system_subdir: subdir.into(),
    }
}

/// 伴随 DLL 与转发器落在同一个系统子目录：转发器按自身目录找实现，分开就找不到。
#[test]
fn companions_deploy_next_to_forwarder() {
    let i = ime("IME/Demo");
    let w = Path::new(r"C:\Windows");
    let fwd = system_deploy_path_in(w, &i, &i.dll_x64, false).unwrap();
    for name in &i.dll_companions {
        let c = system_deploy_path_in(w, &i, name, false).unwrap();
        assert_eq!(c.parent(), fwd.parent());
        assert_eq!(c.file_name().unwrap().to_string_lossy(), *name);
    }
}

/// 未配 system_subdir 时没有系统目录落点（就地使用），调用方据此跳过复制。
#[test]
fn no_subdir_means_no_system_target() {
    let i = ime("");
    assert!(system_deploy_path_in(Path::new(r"C:\Windows"), &i, "impl_x64.dll", false).is_none());
}

/// 伴随 DLL 缺失要报错而不是静默跳过——否则会注册出一个转发不通的 COM 服务器。
#[test]
fn missing_companion_is_an_error() {
    let missing = std::env::temp_dir().join("wind_installer_no_such_companion.dll");
    let _ = std::fs::remove_file(&missing);
    assert!(deploy_companion(&missing, &missing).is_err());
}
