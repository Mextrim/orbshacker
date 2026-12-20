use std::fs;
use std::sync::OnceLock;
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct SteamHelper;

impl SteamHelper {
    pub fn is_process_running(executable: &str) -> bool {
        #[cfg(windows)]
        {
            let Some(name) = Path::new(executable).file_name() else {
                return false;
            };
            let target = name.to_string_lossy();
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            let Ok(output) = Command::new("tasklist")
                .args(["/FO", "CSV", "/NH"])
                .creation_flags(CREATE_NO_WINDOW)
                .output()
            else {
                return false;
            };
            let processes = String::from_utf8_lossy(&output.stdout);
            processes.lines().any(|line| {
                line.split('"')
                    .nth(1)
                    .is_some_and(|process| process.eq_ignore_ascii_case(&target))
            })
        }

        #[cfg(not(windows))]
        {
            let _ = executable;
            false
        }
    }

    pub fn launch_game(app_id: u64) -> Result<(), String> {
        let steam_path = Self::find_steam_path()
            .ok_or_else(|| "Не удалось найти Steam. Установите и запустите Steam, затем повторите.".to_string())?;
        let steam_exe = steam_path.join("steam.exe");
        if !steam_exe.exists() {
            return Err(format!("Не найден исполняемый файл Steam: {}", steam_exe.display()));
        }

        let mut command = Command::new(steam_exe);
        command.arg("-applaunch").arg(app_id.to_string());

        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            command.creation_flags(CREATE_NO_WINDOW);
        }

        command
            .spawn()
            .map_err(|error| format!("Не удалось запустить игру через Steam: {error}"))?;
        Ok(())
    }

    pub fn find_steam_path() -> Option<PathBuf> {
        static CACHED_STEAM_PATH: OnceLock<Option<PathBuf>> = OnceLock::new();
        CACHED_STEAM_PATH.get_or_init(|| {
            Self::find_steam_path_impl()
        }).clone()
    }

    fn find_steam_path_impl() -> Option<PathBuf> {
        #[cfg(windows)]
        {
            // 1. Try registry query (hidden window to prevent console flash)
            let mut cmd = Command::new("reg");
            cmd.args(["query", r"HKCU\Software\Valve\Steam", "/v", "SteamPath"]);
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                cmd.creation_flags(0x08000000);
            }
            let output = cmd.output();

            if let Ok(out) = output {
                if out.status.success() {
                    let text = String::from_utf8_lossy(&out.stdout);
                    for line in text.lines() {
                        if line.contains("SteamPath") {
                            let parts: Vec<&str> = line.split("REG_SZ").collect();
                            if parts.len() > 1 {
                                let path_str = parts[1].trim().replace('/', "\\");
                                let p = PathBuf::from(path_str);
                                if p.exists() {
                                    return Some(p);
                                }
                            }
                        }
                    }
                }
            }

            // 2. Try default paths
            let candidates = [
                PathBuf::from(r"C:\Program Files (x86)\Steam"),
                PathBuf::from(r"C:\Program Files\Steam"),
                PathBuf::from(r"D:\Steam"),
                PathBuf::from(r"E:\Steam"),
                PathBuf::from(r"G:\st"),
            ];
            for c in candidates {
                if c.exists() {
                    return Some(c);
                }
            }
            None
        }

        #[cfg(not(windows))]
        {
            None
        }
    }

    pub fn get_steamapps_dir() -> Option<PathBuf> {
        let steam = Self::find_steam_path()?;
        let steamapps = steam.join("steamapps");
        if steamapps.exists() {
            Some(steamapps)
        } else {
            let _ = fs::create_dir_all(&steamapps);
            if steamapps.exists() {
                Some(steamapps)
            } else {
                None
            }
        }
    }

    pub fn register_steam_manifest(app_id: u64, game_name: &str) -> Result<PathBuf, String> {
        let steamapps = Self::get_steamapps_dir()
            .ok_or_else(|| "Could not locate Steam installation or steamapps folder.".to_string())?;

        let manifest_path = steamapps.join(format!("appmanifest_{}.acf", app_id));
        if manifest_path.exists() {
            if let Ok(content) = fs::read_to_string(&manifest_path) {
                // Never overwrite a genuinely installed Steam game manifest (without our marker)
                if !content.contains("orbshacker") {
                    return Ok(manifest_path);
                }
            }
        }

        let clean_name = game_name
            .replace([':', '*', '?', '"', '<', '>', '|', '\\', '/', '\0', '\r', '\n'], "");
        let acf_content = format!(
            r#""AppState"
{{
	"appid"		"{app_id}"
	"Universe"		"1"
	"name"		"{clean_name}"
	"StateFlags"		"4"
	"installdir"		"{clean_name}"
	"LastUpdated"		"1730460000"
	"SizeOnDisk"		"50000000000"
	"StagingSize"		"0"
	"buildid"		"15000000"
	"LastOwner"		"76561198000000000"
	"UpdateResult"		"0"
	"BytesToDownload"		"50000000000"
	"BytesDownloaded"		"50000000000"
	"AutoUpdateBehavior"		"0"
	"AllowOtherDownloadsWhileRunning"		"0"
	"ScheduledAutoUpdate"		"0"
	"UserConfig"
	{{
		"language"		"russian"
	}}
	"MountedDepots"
	{{
	}}
	"orbshacker"		"1"
}}
"#,
            app_id = app_id,
            clean_name = clean_name
        );

        fs::write(&manifest_path, acf_content).map_err(|e| e.to_string())?;

        // Also ensure common folder and steam_appid.txt exist
        let common_dir = steamapps.join("common").join(&clean_name);
        if fs::create_dir_all(&common_dir).is_ok() {
            let appid_file = common_dir.join("steam_appid.txt");
            let _ = fs::write(appid_file, app_id.to_string());
        }

        Ok(manifest_path)
    }

    pub fn remove_manifest_if_ours(path: &Path) -> Result<(), String> {
        if path.exists() {
            if let Ok(content) = fs::read_to_string(path) {
                if content.contains("\"orbshacker\"") {
                    let _ = fs::remove_file(path);
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_steam_acf_cleanup_logic() {
        let temp_dir = std::env::temp_dir().join("test_steam_acf");
        let _ = fs::create_dir_all(&temp_dir);
        let path = temp_dir.join("appmanifest_12345.acf");
        let clean_name = "Test Game";
        let acf_content = format!(
            "\"AppState\"\n{{\n\t\"appid\"\t\t\"12345\"\n\t\"name\"\t\t\"{}\"\n\t\"StateFlags\"\t\t\"4\"\n\t\"orbshacker\"\t\t\"1\"\n}}\n",
            clean_name
        );
        fs::write(&path, &acf_content).unwrap();
        assert!(path.exists());
        let _ = SteamHelper::remove_manifest_if_ours(&path);
        assert!(!path.exists());
    }
}
