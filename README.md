<p align="center"><img src="assets/banner.jpg" alt="Totipu with glowing letters under northern lights"></p>

<p align="center">Built with <a href="https://github.com/DrawnUi/DrawnUi.Rust">DrawnUI for Rust</a></p>

<p align="center"><a href="https://totipu.drawnui.net"><img src="docs/play-totipu.png" width="240" alt="Play TOTIPU"></a></p>

# TOTIPU

Connect letters to fill crossword grids with Totipu, your fluffy puzzle companion. Play 50 levels per language in English, French, Spanish, Portuguese, Serbian (Latin) and Russian.

Scenery changes every five levels, from wildflower meadows and blossom groves to crystal peaks and floating islands. Turn off animations in settings to freeze water, grass and insects.

Built with Rust and DrawnUI 1.8.7 for Android, iPhone, Windows and browsers. Play in your browser at [totipu.drawnui.net](https://totipu.drawnui.net). Run `Totipu.exe` for offline play or build from source using instructions below.

## Meet TOTIPU

Tap fluffy Totipu beside prompt to check hint price for free. Only tapping Totipu triggers his voice. Tracing or typing letters plays rising plucks. Correct words chime, unsuccessful guesses make a soft pop and hints twinkle. Completing a level plays a soft victory chime. Sounds controls both character reactions and sparkling notes as letters appear at level start and after shuffling. Toggle Sounds independently of animations. Existing Starspell saves and preferences copy over automatically when corresponding Totipu file is missing.

Portrait stacks puzzle and wheel. Square and wide windows place puzzle on left, wheel on right, and settings in two columns. Resize at any time. Active drags cancel on resize.

## Play

Drag from letter to letter, then release. Drag over matching cells to preview your word in mint green. Move away to hide it. Wheel letters appear clockwise with sparkles on level start and shuffle. Release on wheel or drag toward grid and release to place. Slide back one letter to undo. For English level 1, try C → A → T. Levels 1–2 use three letters, 3–10 use four, 11–20 use five, 21–30 use six, 31–40 use seven and 41–50 return to six with five or six words per board. Each wheel position can be used once per word. Only puzzle answers count. Fully revealed words count automatically, including letters uncovered by hints or crossings.

Type letters and press Enter to submit. Backspace removes one letter. Escape clears selection. Enter after completion opens next level. Shuffle rearranges letters. Shuffle is free. Tap ? to spend 1 gem and reveal one letter in gold. Each completed level earns 2 gems. Players start with 3 gems shared across languages. Existing saves receive credit for completed levels in current run.

Open settings with top-right sliders or F2. Choose System, English, Español, Français, Português, Srpski (Latin) or Русский. Use arrows and Enter to select, Escape to return. Animations and Sounds apply across languages. Desktop always shows keyboard prompt during play. Mobile hides it. Type using matching keyboard layout, including accents, or trace letters directly.

Each language has 50 levels. Progress saves separately per language. Preferences use Totipu-v1.settings and additional languages use Totipu-v1.<code>.save in %LOCALAPPDATA%. English progress saves in **%LOCALAPPDATA%\Totipu-v1.save**. Play again after level 50 restarts from level 1.

## Build and test

Run from folder containing Cargo.toml with Rust MSVC toolchain and Visual Studio C++ build tools installed. First build needs internet for dependencies and prebuilt Skia.

    cargo build --release --locked
    cargo test --release --locked

Puzzle data lives in src/puzzles.txt for English and src/<code>.txt for other languages. Each row starts with wheel letters followed by words with three digits after each colon. Digits represent zero-based column, row and direction (1 across, 0 down) within 7 × 7 grid.


## Native Android

Totipu runs as ARM64 Rust code in Android GameActivity with DrawnUI rendering, AAudio voice playback and app-private saves. Scenery extends to screen edges. Swipe from edge to reveal system bars. Android Back closes settings.

On Windows, set ANDROID_HOME to Android SDK and JAVA_HOME to JDK 17. Install Android SDK platform 36, platform tools, NDK 26.1.10909125 and Rust toolchain. Run from repository root in PowerShell.

    rustup target add aarch64-linux-android
    cargo install cargo-ndk
    ./android.ps1
    ./android.ps1 -Install -Serial DEVICE_SERIAL

Use `adb devices` for serial number or omit `-Serial DEVICE_SERIAL` when only one device is connected. Use `-Offline` with cached dependencies. Output is `target/android/Totipu.apk` for ARM64 devices running Android 8 or newer. Package ID is `net.drawnui.totipu`. Local builds use Android debug signing key for testing. Store distribution requires release signing.

Android manifest and Gradle project live under `android/`. Android Cargo manifest shares Rust game source with Windows and web, and pins DrawnUI Android patches separately.

## Browser build and SEO

Install Node.js, PowerShell, Emscripten SDK and Rust target via `rustup target add wasm32-unknown-emscripten`. Activate emsdk before running `./build.ps1`. Serve contents of `dist/` over HTTPS with directory indexes and application/wasm MIME type. Use Chrome and Playwright for optional checks via `node test-web.cjs`.

Default public URL is https://totipu.drawnui.net/. Set TOTIPU_URL before building to change it. English lives at root, with /es/, /fr/, /pt/, /sr/ (Latin) and /ru/ for translations. Localized HTML, canonical links, language alternates, structured data, social cards, robots.txt and sitemap.xml come from package.cjs and web/pages.json. Desktop renderer generates icon and share artwork without loading player saves.

Opening any language URL selects that language. Choosing System in settings opens corresponding browser language, falling back to English. Progress and preferences use browser local storage for this origin. When storage is blocked, progress lasts only during current game session.

## Google Play

Run `./android.ps1 -PlayBundle` to create `target/android/Totipu-unsigned.aab`. Sign with Google Play upload key before submission. Default APK uses local debug signing. Android settings include offline privacy text from `android/privacy`. Play listing uses https://appomobi.com/privacy/en and dev@appomobi.com. Web packaging copies TOTIPU’s Android notice to `/privacy/`.

To render listing art, set `PLAY_OUT` to an absolute output directory and run `cargo test --locked --release play_store_art`. This uses game rendering code with mobile controls and sample board states. Outputs include Play icon, feature graphic and localized screenshots for phones and tablets.

## Artwork

[Repository banner](assets/banner.jpg) (1280 × 640) doubles as GitHub social preview. [Open Graph image](assets/og.jpg) (1200 × 630) matches web build.

## Visuals in version 1.5.2

Nunito (weight 850) is embedded for offline play. Google Fonts sources and SIL Open Font Licenses are documented in fonts/lobster-OFL.txt and fonts/nunito-OFL.txt.

DrawnUI uses Skia runtime effects in src/sky.sksl, src/orbit.sksl and src/reward.sksl. While playing, water and wheel animate continuously. Above lake horizon, only successful answers and level completion trigger motion. Disable Animations in settings to stop all effects.

## Hire Me

Need an app like this? Building cross-platform apps for desktop, mobile and web. **[Contact](https://taublast.github.io/about/)**

## License

MIT, see [LICENSE](LICENSE).
