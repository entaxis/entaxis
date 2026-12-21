use super::*;

/// A static PIE can have a dynamic segment without an interpreter or
/// shared dependencies. Check the ELF header and both ways to import one.
pub(super) fn elf(data: &[u8]) -> Result<()> {
    require(
        data.starts_with(b"\x7fELF\x02\x01\x01") && data.get(18..20) == Some(&[62, 0]),
        "expected x86-64 ELF64",
    )?;
    let field = |at: usize, n: usize| -> Result<usize> {
        let v = data
            .get(at..at.checked_add(n).ok_or("offset overflow")?)
            .ok_or("truncated ELF")?;
        Ok(v.iter().rev().fold(0usize, |x, &b| x << 8 | b as usize))
    };
    let start = field(32, 8)?;
    let stride = field(54, 2)?;
    let count = field(56, 2)?;
    require(
        stride == 56
            && count > 0
            && start
                .checked_add(stride * count)
                .is_some_and(|end| end <= data.len()),
        "invalid program headers",
    )?;
    let mut load = false;
    for i in 0..count {
        let header = start + i * stride;
        match field(header, 4)? {
            1 => load = true,
            3 => return Err("unexpected ELF interpreter".into()),
            2 => {
                let offset = field(header + 8, 8)?;
                let size = field(header + 32, 8)?;
                require(
                    size % 16 == 0
                        && offset
                            .checked_add(size)
                            .is_some_and(|end| end <= data.len()),
                    "invalid dynamic section",
                )?;
                for j in (offset..offset + size).step_by(16) {
                    require(field(j, 8)? != 1, "unexpected shared library")?;
                }
            }
            _ => {}
        }
    }
    require(load, "missing loadable segment")?;
    for marker in [
        "[workspace.dependencies]",
        "[package]\nname =",
        "git+https://",
        "/.cargo/",
        "/.local/state/",
        "UNLICENSED",
    ] {
        require(
            !data
                .windows(marker.len())
                .any(|window| window == marker.as_bytes()),
            "build metadata in binary",
        )?;
    }
    Ok(())
}

pub(super) fn version(bin: &Path, commit: &str) -> Result<()> {
    let v: Value = serde_json::from_slice(&execute(
        Command::new(bin).env_clear().args(["--version", "--json"]),
    )?)?;
    require(
        valid_commit(commit) && v == json!({"commit":commit,"version":VERSION,"dirty":false}),
        "version or revision mismatch",
    )
}

fn example(bin: &Path, dir: &Path) -> Result<()> {
    let run = |args: &[&str]| execute(Command::new(bin).env_clear().current_dir(dir).args(args));
    let help = String::from_utf8(run(&["--help"])?)?;
    require(
        help.contains("Entaxis Spec") && !help.to_ascii_lowercase().contains("preview"),
        "expected the stable CLI",
    )?;
    let checked: Value =
        serde_json::from_slice(&run(&["check", "--json", "examples/seats.spec"])?)?;
    require(
        checked["digest"].is_string() && checked["diagnostics"] == json!([]),
        "failed check",
    )?;
    let model: Value = serde_json::from_slice(&run(&["model", "--v2", "examples/seats.spec"])?)?;
    require(
        model["version"] == "spec-model/2",
        "unexpected model version",
    )?;
    let trace = String::from_utf8(run(&[
        "sim",
        "examples/seats.spec",
        "--member",
        "Seats/matinee",
    ])?)?;
    check_trace(&trace)?;
    for arg in [
        "build",
        "install",
        "run",
        "deploy",
        "read",
        "write",
        "test",
        "bench",
        "measure",
        "upgrade",
        "create",
        "conformance",
        "observe",
    ] {
        let refused = Command::new(bin)
            .env_clear()
            .current_dir(dir)
            .args([arg, "--help"])
            .output()?;
        require(
            refused.status.code() == Some(2),
            "a command outside the public release was accepted",
        )?;
    }
    Ok(())
}

fn check_trace(trace: &str) -> Result<()> {
    let steps = trace
        .lines()
        .map(serde_json::from_str::<Value>)
        .collect::<std::result::Result<Vec<_>, _>>()?;
    require(steps.len() == 3, "expected three trace entries")?;
    for (i, (event, booked)) in [("reserve", "2"), ("cancel", "1"), ("reserve", "3")]
        .iter()
        .enumerate()
    {
        let step = &steps[i];
        require(
            step["step"] == i + 1
                && step["outcome"] == "moved"
                && step["event"] == *event
                && step["set"]["booked"] == *booked,
            "unexpected reservation trace",
        )?;
    }
    Ok(())
}

pub(super) fn installed(dir: &Path) -> Result<()> {
    let expected = checksums(dir)?;
    require(
        fs::read_to_string(dir.join("SHA256SUMS"))? == expected,
        "installed file set or digest mismatch",
    )?;
    let release: Value = serde_json::from_slice(&fs::read(dir.join("release.json"))?)?;
    require(
        release["name"] == "entaxis-spec"
            && release["version"] == VERSION
            && release["target"] == TARGET
            && release["tag"] == format!("spec-v{VERSION}")
            && release["license"] == "Apache-2.0"
            && release["commands"] == json!(["check", "model", "sim"])
            && release["distribution"].as_str().is_some_and(valid_commit)
            && release["third_party_crates"].as_u64().unwrap_or_default() > 0,
        "invalid release manifest",
    )?;
    for file in [
        "LICENSE",
        "README.md",
        "licenses/third-party.txt",
        "licenses/COPYRIGHT-library.html",
        "licenses/musl.txt",
        "examples/seats.spec",
    ] {
        require(
            fs::metadata(dir.join(file))?.len() > 0,
            "missing release content",
        )?;
    }
    let bin = dir.join("bin/spec");
    let bytes = fs::read(&bin)?;
    require(
        release["binary_sha256"] == hex(&bytes),
        "binary digest mismatch",
    )?;
    elf(&bytes)?;
    version(&bin, release["spec"].as_str().ok_or("missing commit")?)?;
    example(&bin, dir)?;
    println!("Verified Linux x86-64, clean revision, checksums and all three commands.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn truncated_headers_and_dynamic_dependencies_fail() {
        let mut bytes = vec![0u8; 192];
        bytes[..7].copy_from_slice(b"\x7fELF\x02\x01\x01");
        bytes[18] = 62;
        bytes[32] = 64;
        bytes[54] = 56;
        bytes[56] = 2;
        bytes[64] = 1;
        bytes[120] = 2;
        bytes[128] = 176;
        bytes[152] = 16;
        elf(&bytes).unwrap();
        for n in 0..bytes.len() {
            assert!(elf(&bytes[..n]).is_err());
        }
        bytes[176] = 1;
        assert!(elf(&bytes).is_err());
        bytes[120] = 3;
        assert!(elf(&bytes).is_err());
        bytes[120] = 0;
        bytes.extend(b"[workspace.dependencies]");
        assert!(elf(&bytes).is_err());
    }

    #[test]
    fn reject_skips_extra_commands_and_wrong_values() {
        let trace = [("reserve", "2"), ("cancel", "1"), ("reserve", "3")]
            .iter()
            .enumerate()
            .map(|(i, (event, booked))| {
                json!({"step":i+1,"event":event,"outcome":"moved","set":{"booked":booked}})
                    .to_string()
                    + "\n"
            })
            .collect::<String>();
        check_trace(&trace).unwrap();
        assert!(check_trace("").is_err());
        assert!(check_trace(&(trace.clone() + &trace)).is_err());
        assert!(check_trace(&trace.replace("cancel", "reserve")).is_err());
        assert!(check_trace(&trace.replace("\"3\"", "\"2\"")).is_err());
    }
}
