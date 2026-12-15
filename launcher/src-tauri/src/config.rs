use std::{
    env, fs,
    io::Read,
    path::{Component, Path, PathBuf},
};

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};

use crate::settings::{self, DEFAULT, SETTINGS};

pub const GAME_EXE: &str = "game_scarlett_master.exe";
pub const THEME_TOKENS: &[&str] = &[
    "bg",
    "bg-elevated",
    "surface",
    "surface-hover",
    "border",
    "border-strong",
    "fg",
    "fg-muted",
    "fg-subtle",
    "accent",
    "accent-fg",
    "ok",
    "warn",
    "danger",
];

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Paths {
    pub game_dir: PathBuf,
    pub larp_exe: PathBuf,
    pub data_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub bindings: PathBuf,
    pub shader_replace: PathBuf,
    /// Extra mods folder (`ICEBR_MODS_DIR`), searched before `mods` beside icebr.exe.
    pub mods_dir: PathBuf,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PlayStationInput {
    #[default]
    Auto,
    Native,
    Sdl,
}

// Read the old checkbox only when the new selection is absent. A serde
// alias would reject configs containing both keys as a duplicate field.
mod ds_input {
    use super::PlayStationInput;
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<PlayStationInput, D::Error> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct SavedInput {
            ds_input: Option<PlayStationInput>,
            #[serde(default)]
            ds_prefer_native: bool,
        }
        let saved = SavedInput::deserialize(deserializer)?;
        Ok(saved.ds_input.unwrap_or(if saved.ds_prefer_native {
            PlayStationInput::Native
        } else {
            PlayStationInput::Auto
        }))
    }

    pub fn serialize<S: Serializer>(mode: &PlayStationInput, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_map([("dsInput", mode)])
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LaunchOptions {
    pub console: String,
    pub resolution: String,
    pub skip_intro: bool,
    pub stream_budget: Option<u64>,
    pub card_budget: Option<u64>,
    pub kept_mips_mb: Option<u64>,
    pub ultimate_edition: bool,
    pub vice_city_pack: bool,
    pub dlss_preset: String,
    pub dlss_int8: String,
    pub rt: String,
    pub mip_bias: Option<f32>,
    pub subrender_workers: u8,
    pub lazy_pipelines: bool,
    pub prepare_mode: String,
    pub perf_overlay: bool,
    pub hide_pipeline_banner: bool,
    pub auto_minimize: bool,
    pub game_language: String,
    pub ultrawide: bool,
    pub disable_native_mods: bool,
    pub allow_tearing: bool,
    pub vsync: bool,
    pub async_compute: bool,
    pub weather_fix: bool,
    pub gpu_crash_diagnostics: bool,
    #[serde(flatten, with = "ds_input")]
    pub ds_input: PlayStationInput,
    pub ds_triggers: bool,
    pub ds_trigger_strength: String,
    pub ds_lightbar: String,
    pub ds_haptics: bool,
    pub dstorage_cache_gb: Option<u64>,
    pub use_mfg_unlocker: bool,
    pub mfg_unlocker: PathBuf,
}

impl Default for LaunchOptions {
    fn default() -> Self {
        Self {
            console: "series-s".into(),
            resolution: DEFAULT.into(),
            skip_intro: true,
            stream_budget: None,
            card_budget: None,
            kept_mips_mb: None,
            ultimate_edition: false,
            vice_city_pack: false,
            dlss_preset: DEFAULT.into(),
            dlss_int8: "off".into(),
            rt: "hardware".into(),
            mip_bias: None,
            subrender_workers: 8,
            lazy_pipelines: false,
            prepare_mode: "full".into(),
            perf_overlay: false,
            hide_pipeline_banner: false,
            auto_minimize: true,
            game_language: "auto".into(),
            ultrawide: false,
            disable_native_mods: false,
            allow_tearing: true,
            vsync: false,
            async_compute: true,
            weather_fix: false,
            gpu_crash_diagnostics: false,
            ds_input: PlayStationInput::Auto,
            ds_triggers: true,
            ds_trigger_strength: "strong".into(),
            ds_lightbar: "dynamic".into(),
            ds_haptics: true,
            dstorage_cache_gb: None,
            use_mfg_unlocker: false,
            mfg_unlocker: PathBuf::new(),
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct Theme {
    pub preset: String,
    pub colors: settings::Values,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            preset: "ember".into(),
            colors: Default::default(),
        }
    }
}

pub(crate) use crate::platform::system_language;
fn default_language() -> String {
    "auto".into()
}

pub const SUPPORTED_LANGUAGES: &[&str] = &[
    "auto", "ar", "en", "zh-CN", "zh-TW", "es", "pt-BR", "fr", "de", "ru", "it", "pl", "tr", "ko",
];

pub const SUPPORTED_GAME_LANGUAGES: &[&str] = &[
    "auto", "en-US", "fr-FR", "de-DE", "it-IT", "es-ES", "es-MX", "pt-BR", "pt-PT", "ru-RU",
    "pl-PL", "ko-KR", "zh-CN", "zh-TW",
];

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct Config {
    #[cfg(target_os = "linux")]
    pub(crate) linux: crate::platform::Options,
    pub paths: Paths,
    pub launch: LaunchOptions,
    pub theme: Theme,
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(rename = "rememberWindowState")]
    pub remember_window_state: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            #[cfg(target_os = "linux")]
            linux: Default::default(),
            paths: Paths::default(),
            launch: LaunchOptions::default(),
            theme: Theme::default(),
            language: default_language(),
            remember_window_state: true,
        }
    }
}

impl Config {
    pub fn initial(base: &Path) -> Self {
        crate::platform::initial(base)
    }

    /// Read saved settings without migrating anything. Updates use this while they
    /// own settings, and window restoration uses it before bootstrap takes the lock.
    pub fn read_saved(base: &Path) -> Result<Option<Self>> {
        let path = base.join("launcher-config.json");
        match fs::read(&path) {
            Ok(bytes) => {
                // serde_json rejects a UTF-8 byte order mark, which Windows editors add.
                let json = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes);
                serde_json::from_slice(json)
                    .map(Some)
                    .with_context(|| format!("Reading {}", path.display()))
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error).with_context(|| format!("Opening {}", path.display())),
        }
    }

    pub fn load(base: &Path) -> Result<Self> {
        match Self::read_saved(base)? {
            Some(mut config) => {
                #[cfg(target_os = "linux")]
                crate::platform::Environment::capture().populate(&mut config)?;
                let beside = env::current_exe()
                    .ok()
                    .and_then(|exe| exe.parent().map(Path::to_owned));
                let mut dirty = crate::platform::migrate_core(&mut config.paths, beside.as_deref());
                let clamped = config.launch.subrender_workers.clamp(5, 8);
                if clamped != config.launch.subrender_workers {
                    config.launch.subrender_workers = clamped;
                    dirty = true;
                }
                if config.launch.rt != "hardware" {
                    config.launch.rt = "hardware".into();
                    dirty = true;
                }
                if !SUPPORTED_LANGUAGES.contains(&config.language.as_str()) {
                    config.language = default_language();
                    dirty = true;
                }
                if !SUPPORTED_GAME_LANGUAGES.contains(&config.launch.game_language.as_str()) {
                    config.launch.game_language = "auto".into();
                    dirty = true;
                }
                if dirty {
                    let _ = config.save(base);
                }
                Ok(config)
            }
            None => {
                crate::platform::ready(base)?;
                Ok(Self::initial(base))
            },
        }
    }

    pub fn save(&self, base: &Path) -> Result<()> {
        self.validate()?;
        #[cfg(target_os = "linux")]
        let saved = &crate::platform::for_storage(self);
        #[cfg(windows)]
        let saved = self;
        let mut bytes = serde_json::to_vec_pretty(saved)?;
        bytes.push(b'\n');
        settings::atomic_write(&base.join("launcher-config.json"), &bytes)
    }

    pub fn validate(&self) -> Result<()> {
        #[cfg(target_os = "linux")]
        self.linux.overrides()?;
        let options = &self.launch;
        ensure!(
            matches!(options.console.as_str(), "series-x" | "series-s"),
            "Choose a console"
        );
        ensure!(
            options.resolution == DEFAULT
                || SETTINGS.iter().any(|def| {
                    def.key == "resolution"
                        && def
                            .choices
                            .iter()
                            .any(|choice| choice.text == options.resolution)
                }),
            "Choose a supported resolution"
        );
        ensure!(
            matches!(
                options.dlss_preset.as_str(),
                "default" | "M" | "L" | "K" | "J" | "E" | "D" | "C" | "B" | "A"
            ),
            "Choose a supported DLSS preset"
        );
        ensure!(
            matches!(
                options.dlss_int8.as_str(),
                "off"
                    | "auto-precision"
                    | "auto-performance"
                    | "m-int8"
                    | "m-perf"
                    | "l-int8"
                    | "l-perf"
            ),
            "Choose a supported DLSS INT8 mode"
        );
        ensure!(
            matches!(options.rt.as_str(), "hardware" | "off"),
            "Choose a ray tracing mode"
        );
        ensure!(
            SUPPORTED_LANGUAGES.contains(&self.language.as_str()),
            "Choose a supported launcher language"
        );
        ensure!(
            SUPPORTED_GAME_LANGUAGES.contains(&options.game_language.as_str()),
            "Choose a supported game language"
        );
        ensure!(
            options.mip_bias.is_none_or(f32::is_finite),
            "Mip bias must be a finite number"
        );
        ensure!(
            matches!(options.prepare_mode.as_str(), "full" | "balanced" | "fast"),
            "Choose a supported shader preparation mode"
        );
        ensure!(
            (5..=8).contains(&options.subrender_workers),
            "Subrender workers must be between 5 and 8"
        );
        for (label, value) in [
            ("Stream budget", options.stream_budget),
            ("Card budget", options.card_budget),
        ] {
            ensure!(
                value.is_none_or(|amount| (1..=(u64::MAX >> 20)).contains(&amount)),
                "{label} must be a positive number of MB"
            );
        }
        ensure!(
            options
                .dstorage_cache_gb
                .is_none_or(|amount| amount <= (u64::MAX >> 30)),
            "DirectStorage cache cap is too large"
        );
        ensure!(
            matches!(
                self.theme.preset.as_str(),
                "ember" | "obsidian" | "paper" | "zinc" | "chalk"
            ),
            "Unknown theme"
        );
        for (key, value) in &self.theme.colors {
            let digits = value.strip_prefix('#').unwrap_or("");
            ensure!(
                THEME_TOKENS.contains(&key.as_str())
                    && digits.len() == 6
                    && digits.bytes().all(|digit| digit.is_ascii_hexdigit()),
                "Invalid theme color {key}"
            );
        }
        if !self.paths.bindings.as_os_str().is_empty()
            && !self.paths.game_dir.as_os_str().is_empty()
        {
            validate_bindings_target(&self.paths.game_dir, &self.paths.bindings)?;
        }
        Ok(())
    }
}

pub fn absolute(path: &Path) -> Result<PathBuf> {
    ensure!(path.is_absolute(), "Choose an absolute path");
    // Keep the user-facing Windows path syntax for arguments and environment variables.
    Ok(path.to_owned())
}

fn is_in_source_tree(path: &Path) -> bool {
    path.ancestors().any(|dir| dir.join(".icebr-root").is_file())
}

fn resolved_path(path: &Path) -> Result<PathBuf> {
    let mut cursor = path;
    while !cursor.exists() {
        cursor = cursor.parent().context("This drive does not exist")?;
    }
    let mut resolved = cursor.canonicalize()?;
    let suffix = path.strip_prefix(cursor)?;
    for component in suffix.components() {
        match component {
            Component::Normal(part) => resolved.push(part),
            Component::ParentDir => {
                resolved.pop();
            }
            Component::CurDir => {}
            Component::Prefix(_) | Component::RootDir => {}
        }
    }
    Ok(resolved)
}

fn path_key(path: &Path) -> String {
    path.to_string_lossy()
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_ascii_lowercase()
}

fn paths_overlap(left: &Path, right: &Path) -> bool {
    let left = path_key(left);
    let right = path_key(right);
    left == right || left.starts_with(&(right.clone() + "\\")) || right.starts_with(&(left + "\\"))
}

/// Prevent ICEBR's writable trees from sharing VODKA's known legacy state or runtime folder.
fn legacy_state_paths(appdata: Option<&Path>, local: Option<&Path>) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if let Some(roaming) = appdata {
        paths.push(roaming.join("app.skuza.vodka").join("data"));
        paths.push(roaming.join("app.skuza.vodka").join("cache"));
    }
    if let Some(local) = local {
        paths.extend([
            local.join("app.skuza.vodka").join("data"),
            local.join("app.skuza.vodka").join("cache"),
            local.join("larp").join("data"),
            local.join("larp").join("cache"),
        ]);
    }
    paths
}

fn reject_vodka_state_collision_at(
    path: &Path,
    appdata: Option<&Path>,
    local: Option<&Path>,
) -> Result<()> {
    let target = resolved_path(path)?;
    for legacy in legacy_state_paths(appdata, local) {
        let legacy_resolved = resolved_path(&legacy).unwrap_or(legacy);
        ensure!(
            !paths_overlap(&target, &legacy_resolved),
            "ICEBR data/cache cannot overlap VODKA's legacy data or cache folders. Choose a separate ICEBR folder."
        );
    }
    for dir in target.ancestors() {
        if ["icebr.exe", "icebr-launcher.exe", "vodka.exe", "vodka-launcher.exe", "larp.exe", "larp-launcher.exe"]
            .iter()
            .any(|name| dir.join(name).is_file())
        {
            anyhow::bail!(
                "ICEBR data/cache cannot be stored inside a VODKA/LARP installation. Choose a separate ICEBR folder."
            );
        }
    }
    Ok(())
}

fn reject_vodka_state_collision(path: &Path) -> Result<()> {
    let appdata = env::var_os("APPDATA").map(PathBuf::from);
    let local = env::var_os("LOCALAPPDATA").map(PathBuf::from);
    reject_vodka_state_collision_at(path, appdata.as_deref(), local.as_deref())
}

pub fn validate_bindings_target(game_dir: &Path, path: &Path) -> Result<()> {
    ensure!(
        game_dir.is_dir(),
        "Select the game folder before configuring key bindings."
    );
    ensure!(
        path.is_absolute() && path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("ini")),
        "Select an absolute .ini file for key bindings."
    );
    let target = resolved_path(path)?;
    let game = resolved_path(game_dir)?;
    ensure!(
        !paths_overlap(&target, &game),
        "Key bindings must be stored outside the game folder. ICEBR uses its private data folder by default."
    );
    Ok(())
}

pub fn validate_state_paths(paths: &Paths) -> Result<()> {
    let data = resolved_path(&data_dir(&paths.data_dir)?)?;
    let cache = resolved_path(&writable_dir(&paths.cache_dir)?)?;
    ensure!(
        !paths_overlap(&data, &cache),
        "ICEBR data and cache folders must be separate and must not contain one another."
    );
    if !paths.game_dir.as_os_str().is_empty() {
        let game = resolved_path(&paths.game_dir)?;
        ensure!(
            !paths_overlap(&data, &game) && !paths_overlap(&cache, &game),
            "ICEBR data/cache folders must remain outside the game directory."
        );
        if !paths.bindings.as_os_str().is_empty() {
            validate_bindings_target(&paths.game_dir, &paths.bindings)?;
        }
    }
    if let Some(runtime_dir) = paths.larp_exe.parent()
        && !runtime_dir.as_os_str().is_empty()
    {
        let runtime = resolved_path(runtime_dir)?;
        ensure!(
            !paths_overlap(&data, &runtime) && !paths_overlap(&cache, &runtime),
            "ICEBR data/cache folders must remain outside the runtime directory."
        );
    }
    Ok(())
}

pub fn writable_dir(path: &Path) -> Result<PathBuf> {
    let path = absolute(path)?;
    reject_vodka_state_collision(&path)?;
    let parent = path
        .ancestors()
        .find(|dir| dir.exists())
        .context("This drive does not exist")?;
    let resolved = parent.canonicalize()?;
    ensure!(resolved.is_dir(), "{} is a file", parent.display());
    ensure!(
        !is_in_source_tree(&resolved),
        "Choose a folder outside the LARP source tree"
    );
    Ok(path)
}

pub fn data_dir(path: &Path) -> Result<PathBuf> {
    ensure!(
        !path.as_os_str().is_empty(),
        "Choose the data directory in Settings → Folders first."
    );
    let dir = writable_dir(path)?;
    writable_dir(&dir.join("7952987A"))?;
    Ok(dir)
}

/// ICEBR only launches a runtime carrying both fork identity and build provenance.
/// These markers are embedded by apps/larp at compile time; the executable is never run
/// merely to identify it.
const ICEBR_RUNTIME_MARKER: &[u8] = b"ICEBR-RUNTIME-ID;";
const ICEBR_BUILD_MARKER: &[u8] = b"ICEBR-BUILD-ID:";

fn has_embedded_marker(path: &Path, marker: &[u8]) -> Result<bool> {
    let mut file = fs::File::open(path)
        .with_context(|| format!("Opening selected runtime {}", path.display()))?;
    let mut chunk = [0u8; 64 * 1024];
    let mut carry = Vec::new();

    loop {
        let read = file.read(&mut chunk)?;
        if read == 0 {
            return Ok(false);
        }
        let mut scan = carry;
        scan.extend_from_slice(&chunk[..read]);
        if scan.windows(marker.len()).any(|part| part == marker) {
            return Ok(true);
        }
        let keep = marker.len().saturating_sub(1);
        carry = scan[scan.len().saturating_sub(keep)..].to_vec();
    }
}

/// A custom path is accepted only when the executable carries ICEBR identity and provenance.
pub fn validate_runner_target(path: &Path) -> Result<()> {
    let resolved = path.canonicalize().ok();
    check_runner_names(path, resolved.as_deref())?;
    ensure!(
        has_embedded_marker(path, ICEBR_RUNTIME_MARKER)?
            && has_embedded_marker(path, ICEBR_BUILD_MARKER)?,
        "This executable is not a verifiable ICEBR runtime build. Select an icebr.exe produced by the ICEBR build process."
    );
    Ok(())
}

fn check_runner_names(path: &Path, resolved: Option<&Path>) -> Result<()> {
    const LAUNCHER: &str =
        "That is the launcher itself. Select the ICEBR runtime in Settings → Folders.";
    for candidate in std::iter::once(path).chain(resolved) {
        if let Some(name) = candidate.file_name() {
            ensure!(
                !name.eq_ignore_ascii_case(GAME_EXE),
                "Select the ICEBR runtime in Settings → Folders."
            );
            ensure!(
                !name.eq_ignore_ascii_case("icebr-launcher.exe")
                    && !name.eq_ignore_ascii_case("vodka-launcher.exe")
                    && !name.eq_ignore_ascii_case("larp-launcher.exe"),
                LAUNCHER
            );
        }
    }
    if let Some(resolved) = resolved {
        ensure!(
            resolved.file_name().is_some_and(|name| name.eq_ignore_ascii_case("icebr.exe")),
            "Select the ICEBR runtime executable (icebr.exe) in Settings → Folders."
        );
    }
    if let Some(given) = resolved
        && let Ok(current) = env::current_exe().and_then(|p| p.canonicalize())
    {
        ensure!(given != current, LAUNCHER);
    }
    Ok(())
}

pub fn validate_path(key: &str, path: &Path) -> Result<()> {
    match key {
        "gameDir" => {
            ensure!(
                absolute(path)?.join(GAME_EXE).is_file(),
                "Select the folder containing {GAME_EXE}"
            );
        }
        "larpExe" => {
            ensure!(
                absolute(path)?.is_file()
                    && path
                        .extension()
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("exe")),
                "Select the ICEBR runtime in Settings → Folders."
            );
            validate_runner_target(path)?;
        }
        "dataDir" => {
            data_dir(path)?;
        }
        "cacheDir" => {
            writable_dir(path)?;
        }
        "modsDir" => {
            ensure!(
                path.as_os_str().is_empty() || absolute(path)?.is_dir(),
                "Select a mods folder"
            );
        }
        "shaderReplace" => {
            ensure!(
                path.as_os_str().is_empty() || absolute(path)?.is_dir(),
                "Select a shader replacement folder"
            );
        }
        "bindings" | "mfgUnlocker" => {
            let ext = if key == "bindings" { "ini" } else { "dll" };
            ensure!(
                path.as_os_str().is_empty()
                    || (absolute(path)?.is_file()
                        && path
                            .extension()
                            .is_some_and(|given| given.eq_ignore_ascii_case(ext))),
                "Select an existing .{ext} file"
            );
        }
        _ => anyhow::bail!("Unknown path field"),
    }
    Ok(())
}

#[cfg(any(windows,test))]
pub fn migrate_core_exe(_: &mut Paths, _: Option<&Path>) -> bool {
    // Never migrate an ICEBR installation to a VODKA/LARP executable.
    // Runtime selection must be explicit and pass validate_runner_target().
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writable_state_rejects_a_vodka_runtime_folder() {
        let temp = tempfile::tempdir().unwrap();
        let runtime = temp.path().join("VODKA");
        fs::create_dir_all(runtime.join("data")).unwrap();
        fs::write(runtime.join("vodka.exe"), b"foreign runtime").unwrap();
        assert!(writable_dir(&runtime.join("data")).is_err());
    }

    #[test]
    fn writable_state_rejects_roaming_vodka_data() {
        let temp = tempfile::tempdir().unwrap();
        let appdata = temp.path().join("Roaming");
        let legacy = appdata.join("app.skuza.vodka").join("data");
        fs::create_dir_all(&legacy).unwrap();
        assert!(
            reject_vodka_state_collision_at(&legacy.join("new"), Some(&appdata), None).is_err()
        );
        let separate = temp.path().join("ICEBR/data");
        fs::create_dir_all(separate.parent().unwrap()).unwrap();
        assert!(reject_vodka_state_collision_at(&separate, Some(&appdata), None).is_ok());
    }

    #[test]
    fn bindings_target_cannot_write_inside_game_directory() {
        let temp = tempfile::tempdir().unwrap();
        let game = temp.path().join("game");
        fs::create_dir_all(&game).unwrap();
        let inside = game.join("bindings.ini");
        let outside = temp.path().join("ICEBR/data/bindings.ini");
        fs::create_dir_all(outside.parent().unwrap()).unwrap();
        assert!(validate_bindings_target(&game, &inside).is_err());
        assert!(validate_bindings_target(&game, &outside).is_ok());
    }

    #[test]
    fn state_paths_reject_data_cache_overlap_and_game_directory_writes() {
        let temp = tempfile::tempdir().unwrap();
        let game = temp.path().join("game");
        fs::create_dir_all(&game).unwrap();
        fs::write(game.join(GAME_EXE), b"fixture").unwrap();
        let base = temp.path().join("icebr");
        let data = base.join("data");
        let cache = data.join("cache");
        let mut paths = Paths {
            game_dir: game,
            larp_exe: base.join("icebr.exe"),
            data_dir: data.clone(),
            cache_dir: cache,
            ..Paths::default()
        };
        assert!(validate_state_paths(&paths).is_err());
        paths.cache_dir = base.join("cache");
        paths.data_dir = paths.game_dir.join("icebr-data");
        assert!(validate_state_paths(&paths).is_err());
    }

    #[test]
    fn runner_requires_the_embedded_icebr_identity() {
        let dir = tempfile::tempdir().unwrap();
        let foreign = dir.path().join("vodka.exe");
        fs::write(&foreign, b"MZ\0VODKA-BUILD-ID:foreign;").unwrap();
        assert!(validate_runner_target(&foreign).is_err());

        let icebr = dir.path().join("icebr.exe");
        fs::write(&icebr, b"MZ\0ICEBR-RUNTIME-ID;0.7.3;ICEBR-BUILD-ID:dev;").unwrap();
        assert!(validate_runner_target(&icebr).is_ok());

        let identity_only = dir.path().join("identity-only.exe");
        fs::write(&identity_only, b"MZ\0ICEBR-RUNTIME-ID;0.7.3;").unwrap();
        assert!(validate_runner_target(&identity_only).is_err());
    }

    #[test]
    fn runner_check_uses_both_selected_and_resolved_names() {
        let alias = Path::new("custom-runner.exe");
        let game = Path::new(GAME_EXE);
        let launcher = Path::new("ICEBR-Launcher.exe");
        assert!(check_runner_names(alias, Some(game)).is_err());
        assert!(check_runner_names(game, Some(alias)).is_err());
        assert!(check_runner_names(alias, Some(launcher)).is_err());
        assert!(check_runner_names(launcher, None).is_err());
        assert!(check_runner_names(alias, Some(Path::new("icebr.exe"))).is_ok());
        assert!(check_runner_names(alias, Some(Path::new("vodka.exe"))).is_err());
        assert!(check_runner_names(alias, Some(Path::new("larp.exe"))).is_err());
    }

    #[test]
    fn playstation_input_migrates_the_checkbox_and_round_trips_one_choice() {
        use PlayStationInput::{Auto, Native, Sdl};
        for (json, expected) in [
            (r#"{}"#, Auto),
            (r#"{"launch":{}}"#, Auto),
            (r#"{"launch":{"dsPreferNative":false}}"#, Auto),
            (r#"{"launch":{"dsPreferNative":true}}"#, Native),
            (r#"{"launch":{"dsPreferNative":true,"dsInput":"sdl"}}"#, Sdl),
            (r#"{"launch":{"dsInput":"auto","dsPreferNative":true}}"#, Auto),
        ] {
            let config: Config = serde_json::from_str(json).unwrap();
            assert_eq!(config.launch.ds_input, expected);
        }
        let mut config = Config::default();
        config.launch.ds_triggers = false;
        config.launch.ds_haptics = false;
        config.launch.ds_trigger_strength = "weak".into();
        config.launch.ds_lightbar = "amber".into();
        for (mode, value) in [(Native, "native"), (Sdl, "sdl"), (Auto, "auto")] {
            config.launch.ds_input = mode;
            config.validate().unwrap();
            let saved = serde_json::to_value(&config).unwrap();
            assert_eq!(saved["launch"]["dsInput"], value);
            assert!(saved["launch"].get("dsPreferNative").is_none());
            assert_eq!(serde_json::from_value::<Config>(saved).unwrap(), config);
        }
    }

    #[test]
    fn old_configs_keep_full_preparation_and_modes_round_trip() {
        let mut config: Config = serde_json::from_str(r#"{"launch": {"lazyPipelines": true}}"#).unwrap();
        assert_eq!(config.launch.prepare_mode, "full");
        for mode in ["fast", "balanced", "full"] {
            config.launch.prepare_mode = mode.into();
            config.validate().unwrap();
            let saved = serde_json::to_value(&config).unwrap();
            assert_eq!(saved["launch"]["prepareMode"], mode);
            let restored = serde_json::from_value::<Config>(saved).unwrap();
            assert_eq!(restored.launch.prepare_mode, mode);
            assert!(restored.launch.lazy_pipelines);
        }
        config.launch.prepare_mode = "unsupported".into();
        assert!(config.validate().is_err());
    }

    #[test]
    fn dlss_int8_defaults_to_off_and_validates_modes() {
        let mut config: Config =
            serde_json::from_str(r#"{"launch": {"dlssPreset": "K"}}"#).unwrap();
        assert_eq!(config.launch.dlss_int8, "off");
        for mode in [
            "off",
            "auto-precision",
            "auto-performance",
            "m-int8",
            "m-perf",
            "l-int8",
            "l-perf",
        ] {
            config.launch.dlss_int8 = mode.into();
            config.validate().unwrap();
        }
        config.launch.dlss_int8 = "unsupported".into();
        assert_eq!(
            config.validate().unwrap_err().to_string(),
            "Choose a supported DLSS INT8 mode"
        );
    }

    #[test]
    fn launcher_language_follows_windows_unless_explicitly_chosen() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("launcher-config.json");
        for (json, expected) in [
            ("{}", "auto"),
            (r#"{"language":"en"}"#, "en"),
            (r#"{"language":"ar"}"#, "ar"),
            (r#"{"language":"unknown"}"#, "auto"),
        ] {
            fs::write(&path, json).unwrap();
            let config = Config::load(dir.path()).unwrap();
            assert_eq!(config.language, expected);
            assert_eq!(config.launch.game_language, "auto");
            config.validate().unwrap();
        }
    }

    #[test]
    fn loads_a_config_saved_with_a_utf8_bom() {
        // Windows PowerShell and older Notepad write UTF-8 with a byte order mark.
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join("launcher-config.json"),
            "\u{feff}{\"language\":\"de\",\"launch\":{\"console\":\"series-x\"}}",
        )
        .unwrap();
        let loaded = Config::load(dir.path()).unwrap();
        assert_eq!(loaded.language, "de");
        assert_eq!(loaded.launch.console, "series-x");
    }

    #[test]
    fn migrates_legacy_rt_off_to_hardware() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join("launcher-config.json"),
            r#"{"launch": {"rt": "off"}}"#,
        )
        .unwrap();
        let loaded = Config::load(dir.path()).unwrap();
        assert_eq!(loaded.launch.rt, "hardware");
    }

    #[test]
    fn legacy_runner_is_never_auto_migrated_to_icebr() {
        let dir = tempfile::tempdir().unwrap();
        let legacy = dir.path().join("larp.exe");
        let icebr = dir.path().join("icebr.exe");
        fs::write(&legacy, b"old").unwrap();
        fs::write(&icebr, b"new").unwrap();
        let mut paths = Paths {
            larp_exe: legacy.clone(),
            ..Paths::default()
        };
        assert!(!migrate_core_exe(&mut paths, None));
        assert_eq!(paths.larp_exe, legacy);
    }

    #[test]
    fn config_round_trips_paths_launch_and_palette() {
        let dir = tempfile::tempdir().unwrap();
        let mut config = Config::initial(dir.path());
        config.launch.resolution = "2560x1440".into();
        config.launch.card_budget = Some(6144);
        config.theme.preset = "paper".into();
        config
            .theme
            .colors
            .insert("accent".into(), "#333333".into());
        config.save(dir.path()).unwrap();
        assert_eq!(Config::load(dir.path()).unwrap(), config);
        config
            .theme
            .colors
            .insert("accent".into(), "#xyzxyz".into());
        assert!(config.save(dir.path()).is_err());
        assert_eq!(
            Config::load(dir.path()).unwrap().theme.colors["accent"],
            "#333333"
        );
    }

}
