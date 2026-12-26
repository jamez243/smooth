//! Which apps belong into a folder for games, for work with pictures, and so on. By where they are
//! installed if that says it, or else by name.
use crate::config::Purpose;

/// What is known of an app.
#[derive(Clone, Copy, Debug, Default)]
pub struct App<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub target: &'a str,
    /// The folder it is installed in.
    pub place: &'a str,
}

impl Purpose {
    /// The picture of a folder like this.
    pub fn glyph(self) -> &'static str {
        match self {
            Purpose::Own => "folder",
            Purpose::Games => "game",
            Purpose::Ai => "robot",
            Purpose::Development => "code",
            Purpose::Creative => "brush",
            Purpose::Internet => "globe",
            Purpose::Chat => "chat",
            Purpose::Media => "music",
            Purpose::Office => "document",
            Purpose::Tools => "tools",
            Purpose::Words => "idea",
        }
    }
    /// Whole words, in small letters, that give an app of this kind away.
    fn names(self) -> &'static [&'static str] {
        match self {
            Purpose::Own | Purpose::Words => &[],
            Purpose::Games => &[
                "steam",
                "epic games launcher",
                "gog galaxy",
                "ea app",
                "ubisoft connect",
                "battle.net",
                "riot client",
                "rockstar games launcher",
                "xbox",
                "playnite",
                "minecraft",
                "minecraft launcher",
                "roblox player",
                "roblox",
                "league of legends",
                "valorant",
                "fortnite",
                "genshin impact",
                "world of warcraft",
                "overwatch",
                "hearthstone",
                "diablo",
                "starcraft",
                "solitaire",
                "solitaire & casual games",
                "itch",
                "heroic games launcher",
                "prism launcher",
                "curseforge",
                "retroarch",
                "dolphin emulator",
                "geforce now",
                "amazon games",
                "osu!",
                "final fantasy",
                "call of duty",
                "escape from tarkov",
                "star citizen",
                "path of exile",
            ],
            Purpose::Ai => &[
                "claude",
                "chatgpt",
                "codex",
                "copilot",
                "microsoft 365 copilot",
                "gemini",
                "perplexity",
                "ollama",
                "lm studio",
                "jan",
                "gpt4all",
                "unsloth",
                "unsloth studio",
                "msty",
                "anythingllm",
                "open webui",
                "comfyui",
                "stability matrix",
                "invokeai",
                "pinokio",
                "cursor",
                "windsurf",
                "antigravity",
                "t3 code",
                "t3 chat",
                "opencode",
                "diffusionbee",
                "fooocus",
                "whisper",
                "superwhisper",
                "wispr flow",
                "cherry studio",
                "chatbox",
                "koboldcpp",
                "text generation webui",
                "poe",
                "grok",
                "mistral",
                "deepseek",
                "nvidia chatrtx",
                "ai playground",
            ],
            Purpose::Development => &[
                "visual studio",
                "visual studio code",
                "vscodium",
                "cursor",
                "windsurf",
                "antigravity",
                "zed",
                "sublime text",
                "notepad++",
                "intellij idea",
                "pycharm",
                "webstorm",
                "phpstorm",
                "clion",
                "rider",
                "goland",
                "rustrover",
                "rubymine",
                "datagrip",
                "android studio",
                "eclipse",
                "netbeans",
                "github desktop",
                "git",
                "git bash",
                "git gui",
                "gitkraken",
                "sourcetree",
                "fork",
                "docker desktop",
                "podman desktop",
                "postman",
                "insomnia",
                "bruno",
                "windows terminal",
                "terminal",
                "powershell",
                "wezterm",
                "alacritty",
                "python",
                "idle",
                "anaconda",
                "jupyter",
                "node.js",
                "wsl",
                "ubuntu",
                "debian",
                "dbeaver",
                "ssms",
                "sql server management studio",
                "mysql workbench",
                "pgadmin",
                "wireshark",
                "putty",
                "winscp",
                "filezilla",
                "unity hub",
                "unity",
                "unreal engine",
                "godot",
                "arduino ide",
                "t3 code",
                "codex",
                "opencode",
                "neovim",
                "vim",
                "emacs",
                "developer powershell",
                "developer command prompt",
                "dev home",
                "qt creator",
                "xampp",
            ],
            Purpose::Creative => &[
                "photoshop",
                "illustrator",
                "indesign",
                "premiere pro",
                "premiere",
                "after effects",
                "lightroom",
                "lightroom classic",
                "adobe creative cloud",
                "creative cloud",
                "adobe express",
                "media encoder",
                "audition",
                "blender",
                "gimp",
                "inkscape",
                "krita",
                "figma",
                "canva",
                "affinity",
                "affinity designer",
                "affinity photo",
                "affinity publisher",
                "davinci resolve",
                "capcut",
                "obs studio",
                "audacity",
                "fl studio",
                "ableton live",
                "reaper",
                "paint",
                "paint 3d",
                "paint.net",
                "clipchamp",
                "coreldraw",
                "sketchup",
                "autocad",
                "fusion",
                "autodesk fusion",
                "freecad",
                "cinema 4d",
                "maya",
                "3ds max",
                "zbrush",
                "substance",
                "darktable",
                "rawtherapee",
                "kdenlive",
                "shotcut",
                "vegas pro",
                "filmora",
                "handbrake",
                "comfyui",
                "aseprite",
                "clip studio paint",
                "bambu studio",
                "orcaslicer",
                "prusaslicer",
                "cura",
                "photos",
                "streamlabs",
            ],
            Purpose::Internet => &[
                "google chrome",
                "chrome",
                "firefox",
                "microsoft edge",
                "edge",
                "brave",
                "opera",
                "opera gx",
                "vivaldi",
                "arc",
                "zen browser",
                "tor browser",
                "librewolf",
                "chromium",
                "safari",
                "waterfox",
                "floorp",
                "qbittorrent",
                "transmission",
                "deluge",
                "utorrent",
                "google drive",
                "dropbox",
                "onedrive",
                "nextcloud",
                "mega",
                "megasync",
                "free download manager",
                "internet download manager",
                "nordvpn",
                "protonvpn",
                "proton vpn",
                "mullvad vpn",
                "expressvpn",
                "surfshark",
                "tailscale",
                "wireguard",
                "openvpn",
                "cloudflare warp",
            ],
            Purpose::Chat => &[
                "discord",
                "slack",
                "microsoft teams",
                "teams",
                "zoom",
                "zoom workplace",
                "whatsapp",
                "telegram",
                "signal",
                "messenger",
                "skype",
                "element",
                "viber",
                "wechat",
                "line",
                "teamspeak",
                "mumble",
                "guilded",
                "webex",
                "google chat",
                "google meet",
                "beeper",
                "outlook",
                "thunderbird",
                "mail",
                "phone link",
                "facetime",
                "instagram",
                "facebook",
                "threads",
                "bluesky",
                "mastodon",
                "reddit",
                "x",
                "tiktok",
                "linkedin",
                "vesktop",
                "proton mail",
                "mailbird",
                "spark",
            ],
            Purpose::Media => &[
                "spotify",
                "vlc",
                "vlc media player",
                "itunes",
                "apple music",
                "apple tv",
                "netflix",
                "disney+",
                "prime video",
                "amazon prime video",
                "hulu",
                "max",
                "hbo max",
                "youtube",
                "youtube music",
                "plex",
                "plexamp",
                "jellyfin",
                "jellyfin media player",
                "kodi",
                "emby",
                "stremio",
                "media player",
                "windows media player",
                "mpv",
                "mpc-hc",
                "potplayer",
                "foobar2000",
                "musicbee",
                "winamp",
                "tidal",
                "deezer",
                "amazon music",
                "soundcloud",
                "audible",
                "kindle",
                "calibre",
                "twitch",
                "crunchyroll",
                "films & tv",
                "movies & tv",
                "photos",
                "pocket casts",
                "aimp",
                "roon",
                "cider",
                "qobuz",
            ],
            Purpose::Office => &[
                "word",
                "excel",
                "powerpoint",
                "outlook",
                "onenote",
                "microsoft access",
                "publisher",
                "visio",
                "microsoft project",
                "microsoft 365",
                "office",
                "libreoffice",
                "libreoffice writer",
                "libreoffice calc",
                "libreoffice impress",
                "openoffice",
                "onlyoffice",
                "wps office",
                "adobe acrobat",
                "acrobat reader",
                "foxit",
                "foxit pdf reader",
                "sumatrapdf",
                "notion",
                "notion calendar",
                "obsidian",
                "evernote",
                "todoist",
                "microsoft to do",
                "to do",
                "trello",
                "asana",
                "clickup",
                "monday",
                "linear",
                "calendar",
                "sticky notes",
                "google docs",
                "google sheets",
                "google slides",
                "docusign",
                "quickbooks",
                "teams",
                "microsoft teams",
                "zotero",
                "logseq",
                "joplin",
                "notepad",
                "power bi",
                "power bi desktop",
                "grammarly",
                "ticktick",
                "anytype",
            ],
            Purpose::Tools => &[
                "7-zip",
                "7-zip file manager",
                "winrar",
                "winzip",
                "nanazip",
                "powertoys",
                "everything",
                "task manager",
                "control panel",
                "settings",
                "calculator",
                "snipping tool",
                "file explorer",
                "registry editor",
                "disk cleanup",
                "defragment and optimize drives",
                "resource monitor",
                "performance monitor",
                "event viewer",
                "services",
                "system information",
                "device manager",
                "computer management",
                "command prompt",
                "ccleaner",
                "malwarebytes",
                "windows security",
                "bitwarden",
                "1password",
                "keepass",
                "keepassxc",
                "lastpass",
                "proton pass",
                "anydesk",
                "teamviewer",
                "rustdesk",
                "parsec",
                "remote desktop connection",
                "remote desktop",
                "msi afterburner",
                "hwinfo",
                "hwinfo64",
                "hwmonitor",
                "cpu-z",
                "gpu-z",
                "crystaldiskinfo",
                "crystaldiskmark",
                "nvidia app",
                "nvidia control panel",
                "geforce experience",
                "amd software",
                "logitech g hub",
                "logi options+",
                "razer synapse",
                "icue",
                "corsair icue",
                "armoury crate",
                "steelseries gg",
                "rufus",
                "balenaetcher",
                "ventoy",
                "treesize",
                "windirstat",
                "wiztree",
                "autohotkey",
                "sharex",
                "greenshot",
                "lightshot",
                "revo uninstaller",
                "bulk crap uninstaller",
                "rainmeter",
                "wallpaper engine",
                "fan control",
                "signalrgb",
                "openrgb",
                "virtualbox",
                "oracle virtualbox",
                "vmware workstation",
                "macrium reflect",
                "clock",
                "alarms & clock",
                "magnifier",
                "character map",
                "synology drive",
                "syncthing",
                "nzxt cam",
                "intel driver & support assistant",
                "samsung magician",
                "dell supportassist",
                "lenovo vantage",
                "myasus",
                "stream deck",
            ],
        }
    }
    /// Words that can stand anywhere in a name.
    fn hints(self) -> &'static [&'static str] {
        match self {
            Purpose::Ai => &["gpt", "llm", "diffusion", "copilot"],
            Purpose::Creative => &["photoshop", "illustrator", "premiere", "after effects", "lightroom", "affinity", "davinci resolve"],
            Purpose::Development => &["visual studio", "jetbrains", "sdk", "python", "powershell", "ubuntu"],
            Purpose::Office => &["libreoffice", "acrobat"],
            _ => &[],
        }
    }
}

/// Folders that only games are installed into.
const GAME_PLACES: &[&str] = &[
    "\\steamapps\\common\\",
    "\\epic games\\",
    "\\gog games\\",
    "\\gog galaxy\\games\\",
    "\\riot games\\",
    "\\xboxgames\\",
    "\\ubisoft game launcher\\games\\",
    "\\ea games\\",
    "\\origin games\\",
    "\\rockstar games\\",
    "\\amazon games\\library\\",
    "\\itch\\apps\\",
    "\\battle.net games\\",
];
/// What comes along with an app and is not one.
const NOT_APPS: &[&str] = &["uninstall", "readme", "release notes", "manual", "documentation", "help", "website", "crash reporter", "support", "changelog", "faq", "license"];
/// Things on Steam that are not games.
const STEAM_TOOLS: &[&str] = &["wallpaper engine", "steamvr", "blender", "soundpad", "aseprite", "krita", "godot", "obs studio", "rpg maker", "fpsvr", "lossless scaling", "3dmark"];

/// Folders of the Start menu with nothing but tools in them.
const TOOL_FOLDERS: &[&str] = &[
    "administrative tools",
    "windows administrative tools",
    "windows tools",
    "accessibility",
    "windows ease of access",
    "system tools",
    "windows system",
    "windows kits",
    "windows powershell",
    "startup",
];
/// Whole names, and words in names, of what hardly anyone opens from a list.
const RARE: &[&str] = &[
    "run",
    "tips",
    "get help",
    "get started",
    "narrator",
    "magnifier",
    "services",
    "settings",
    "control panel",
    "voice access",
    "live captions",
    "feedback hub",
    "dev home",
    "idle",
    "wordpad",
    "quick assist",
    "windows backup",
    "windows security",
    "command prompt",
    "terminal preview",
];
const RARE_WORDS: &[&str] = &[
    "disk cleanup",
    "db browser",
    "odbc",
    "on-screen keyboard",
    "character map",
    "defragment",
    "optimize drives",
    "event viewer",
    "registry editor",
    "resource monitor",
    "performance monitor",
    "computer management",
    "component services",
    "iscsi initiator",
    "local security policy",
    "print management",
    "recovery drive",
    "system configuration",
    "system information",
    "task scheduler",
    "memory diagnostic",
    "defender firewall",
    "steps recorder",
    "speech recognition",
    "remote desktop connection",
    "fax and scan",
    "media player legacy",
    "math input panel",
    "powershell",
    "module docs",
    "package manager",
    "developer prompt",
    "native tools",
    "cross tools",
    "git cmd",
    "git gui",
    "spreadsheet compare",
    "database compare",
    "telemetry",
    "language preferences",
    "updater",
    "update",
    "repair",
    "uninstaller",
    "configuration",
    "configure",
    "configurator",
    "preferences",
    "settings",
    "setup",
    "driver",
    "diagnostic",
    "diagnostics",
    "troubleshoot",
    "troubleshooter",
    "safe mode",
    "reset",
];
/// Programs of Windows itself that are worth a place.
const WINDOWS_APPS: &[&str] = &["notepad.exe", "mspaint.exe", "snippingtool.exe", "calc.exe", "explorer.exe", "taskmgr.exe"];

/// Whether hardly anyone opens this from a list. `folder`: where it lies in the Start menu.
pub fn rare(app: App, folder: &str) -> bool {
    let name = plain(app.name);
    let steam = app.id.starts_with("steam:");
    let target = app.target.to_lowercase().replace('/', "\\");
    let file = target.rsplit('\\').next().unwrap_or("");
    let windows = target.contains(":\\windows\\") && !WINDOWS_APPS.contains(&file);
    !steam
        && (windows
            || TOOL_FOLDERS.contains(&folder.to_lowercase().as_str()) && !WINDOWS_APPS.contains(&file)
            || RARE.contains(&name.as_str())
            || RARE_WORDS.iter().chain(NOT_APPS).any(|w| has(&name, w)))
}

/// Small letters, no versions in brackets, no "(64-bit)", no numbers at the end.
fn plain(name: &str) -> String {
    let mut s = name.to_lowercase().replace(['®', '™', '©'], "");
    if let Some(at) = s.find(" (") {
        s.truncate(at);
    }
    let mut words: Vec<&str> = s.split_whitespace().collect();
    while words.len() > 1 && words.last().is_some_and(|w| w.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | 'v' | 'x' | '-'))) {
        words.pop();
    }
    words.join(" ")
}
/// Whether `part` stands in `text` as whole words.
fn has(text: &str, part: &str) -> bool {
    let edge = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric());
    text.match_indices(part).any(|(at, _)| edge(text[..at].chars().next_back()) && edge(text[at + part.len()..].chars().next()))
}

pub fn fits(kind: Purpose, app: App) -> bool {
    let name = plain(app.name);
    if NOT_APPS.iter().any(|n| has(&name, n)) {
        return false;
    }
    if kind == Purpose::Games {
        let steam = app.id.starts_with("steam:") || app.target.starts_with("steam://rungameid/");
        let paths = [app.target, app.place].map(|p| format!("{}\\", p.to_lowercase().replace('/', "\\")));
        // The Epic launcher itself lives next to its games.
        let launcher = paths.iter().any(|p| p.contains("\\epic games\\launcher\\"));
        if (steam || paths.iter().any(|p| GAME_PLACES.iter().any(|g| p.contains(g)))) && !launcher {
            return !STEAM_TOOLS.iter().any(|t| has(&name, t));
        }
        if app.target.starts_with("com.epicgames.launcher://apps/") {
            return true;
        }
    }
    // Makers put their name first: "Adobe Photoshop", "Microsoft Word".
    let short = ["microsoft ", "adobe ", "google ", "mozilla ", "jetbrains ", "windows "].iter().find_map(|m| name.strip_prefix(m)).unwrap_or(&name);
    kind.names().iter().any(|n| *n == name || *n == short) || kind.hints().iter().any(|h| has(&name, h))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn named(name: &str) -> App<'_> {
        App { id: name, name, ..Default::default() }
    }
    fn kinds(name: &str) -> Vec<Purpose> {
        Purpose::ALL.iter().copied().filter(|k| fits(*k, named(name))).collect()
    }
    #[test]
    fn tools_are_rare() {
        let is = |name, target, folder: &str| rare(App { id: "x", name, target, place: "" }, folder);
        for n in ["DB Browser (SQLite)", "Disk Cleanup", "Magnifier", "Uninstall Foo", "Settings", "NVIDIA Driver Updater", "Run", "Windows PowerShell"] {
            assert!(is(n, "", ""), "{n}");
        }
        assert!(is("Event Log", r"C:\Windows\System32\eventvwr.msc", "") && is("Anything", "", "Administrative Tools"));
        for n in ["Google Chrome", "Word", "Notepad", "Claude", "Steam", "Task Manager", "Terminal", "Runescape", "Discord"] {
            assert!(!is(n, "", ""), "{n}");
        }
        assert!(!is("Paint", r"C:\Windows\System32\mspaint.exe", "") && !rare(App { id: "steam:1", name: "Driver", ..Default::default() }, ""));
    }
    #[test]
    fn games_are_told_by_where_they_live() {
        let at = |id, name, target, place| fits(Purpose::Games, App { id, name, target, place });
        assert!(at("steam:620", "Portal 2", "steam://rungameid/620", ""));
        assert!(at("x", "Hades", "D:\\Games\\SteamLibrary\\steamapps\\common\\Hades\\Hades.exe", ""));
        assert!(at("pkg!App", "Forza Horizon 5", "", "C:\\XboxGames\\Forza Horizon 5\\Content"));
        assert!(at("y", "Fall Guys", "com.epicgames.launcher://apps/abc?action=launch", ""));
        assert!(at("z", "Epic Games Launcher", "C:\\Program Files (x86)\\Epic Games\\Launcher\\Portal\\Binaries\\Win64\\EpicGamesLauncher.exe", ""));
        assert!(!at("steam:431960", "Wallpaper Engine", "steam://rungameid/431960", ""));
        assert!(!at("w", "Uninstall Hades", "D:\\SteamLibrary\\steamapps\\common\\Hades\\unins000.exe", ""));
        assert!(!at("v", "Word", "C:\\Program Files\\Microsoft Office\\root\\Office16\\WINWORD.EXE", ""));
    }
    #[test]
    fn the_rest_is_told_by_name() {
        assert_eq!(kinds("Adobe Photoshop 2025"), [Purpose::Creative]);
        assert_eq!(kinds("LM Studio"), [Purpose::Ai]);
        assert_eq!(kinds("Google Chrome"), [Purpose::Internet]);
        assert_eq!(kinds("Discord"), [Purpose::Chat]);
        assert_eq!(kinds("Microsoft Excel"), [Purpose::Office]);
        assert_eq!(kinds("Spotify"), [Purpose::Media]);
        assert_eq!(kinds("7-Zip File Manager"), [Purpose::Tools]);
        assert_eq!(kinds("Python 3.13 (64-bit)"), [Purpose::Development]);
        assert_eq!(kinds("Cursor"), [Purpose::Ai, Purpose::Development]);
        assert!(kinds("Uninstall Discord").is_empty() && kinds("Password Depot").is_empty() && kinds("").is_empty());
    }
    #[test]
    fn every_kind_has_its_picture() {
        assert!(Purpose::ALL.iter().all(|k| crate::glyphs::find(k.glyph()).is_some()));
        for k in Purpose::ALL {
            assert!(k.names().iter().chain(k.hints()).all(|n| *n == n.to_lowercase()), "{k:?}");
        }
    }
}
