use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use landlock::{path_beneath_rules, Access, AccessFs, Ruleset, RulesetAttr, RulesetCreated, RulesetCreatedAttr, RulesetError, ABI};

const KERNEL_RULES: ABI = ABI::V3;
const CERTIFICATE_VARIABLES: [&str; 2] = ["SSL_CERT_FILE", "SSL_CERT_DIR"];
const SYSTEM_PATHS: &[&str] = &[
    "/etc/ca-certificates",
    "/etc/fonts",
    "/etc/host.conf",
    "/etc/hosts",
    "/etc/nsswitch.conf",
    "/etc/pki",
    "/etc/resolv.conf",
    "/etc/ssl",
    "/etc/static",
    "/nix/store",
    "/run/systemd/resolve",
    "/usr/lib/ssl",
    "/usr/local/share",
    "/usr/share",
    "/var/cache/fontconfig",
];
const DEVICES: &[&str] = &["/dev/null", "/dev/random", "/dev/urandom", "/dev/zero"];

fn rules(engine_folder: &Path) -> Result<RulesetCreated, RulesetError> {
    let everything = AccessFs::from_all(KERNEL_RULES);
    let certificates: Vec<PathBuf> = CERTIFICATE_VARIABLES.iter().filter_map(std::env::var_os).map(PathBuf::from).collect();
    Ruleset::default()
        .handle_access(everything)?
        .create()?
        .add_rules(path_beneath_rules([engine_folder], everything))?
        .add_rules(path_beneath_rules(DEVICES, AccessFs::ReadFile | AccessFs::WriteFile))?
        .add_rules(path_beneath_rules(SYSTEM_PATHS, AccessFs::from_read(KERNEL_RULES)))?
        .add_rules(path_beneath_rules(certificates, AccessFs::from_read(KERNEL_RULES)))
}

pub fn limit(command: &mut Command, engine_folder: &Path) -> std::io::Result<()> {
    let mut rules = Some(rules(engine_folder).map_err(std::io::Error::other)?);
    unsafe {
        command.pre_exec(move || match rules.take() {
            Some(rules) => rules.restrict_self().map(|_| ()).map_err(|_| std::io::Error::from(std::io::ErrorKind::PermissionDenied)),
            None => Err(std::io::Error::from(std::io::ErrorKind::PermissionDenied)),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use landlock::RulesetStatus;

    use super::*;

    #[test]
    fn only_the_engine_folder_can_be_read() {
        let folder = std::env::temp_dir().join(format!("typserif-file-access-{}", std::process::id()));
        let engine_folder = folder.join("engine");
        std::fs::create_dir_all(&engine_folder).unwrap();
        std::fs::write(engine_folder.join("main.tex"), "text").unwrap();
        std::fs::write(folder.join("private.txt"), "secret").unwrap();

        let (engine_file, private_file) = (engine_folder.join("main.tex"), folder.join("private.txt"));
        let reads = std::thread::spawn(move || {
            let status = rules(&engine_folder).unwrap().restrict_self().unwrap();
            (status.ruleset, std::fs::read(engine_file).is_ok(), std::fs::read(private_file).is_ok())
        });
        let (status, reads_engine_file, reads_private_file) = reads.join().unwrap();
        std::fs::remove_dir_all(folder).unwrap();

        assert!(reads_engine_file);
        assert!(status == RulesetStatus::NotEnforced || !reads_private_file);
    }
}
