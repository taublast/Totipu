# TOTIPU · Google Play handoff

**Review build 1.5.2 (10502)** · Android phones and tablets · ARM64 · draft for owner approval

Open [Review.html](Review.html) in your browser after extracting the complete ZIP. Switch locale or device, select any screenshot to enlarge it and use arrow keys to browse. Copy listing text from review page or use UTF-8 text files in each listing folder. Nothing has been submitted to Google.

## 1. Confirm before creating or updating Play entry

| Field | Suggested value or decision |
| --- | --- |
| App type and category | Game → Word. Consider word game and crossword tags only if offered in Console. |
| Package | `net.drawnui.totipu`. Confirm ownership and intended package before first upload. If an entry exists, use it and verify next available version code. |
| Default language | English (United States), en-US. Other listings use es-ES, fr-FR, pt-BR, sr (Latin text), ru-RU. |
| Developer and support | AppoMobi · [dev@appomobi.com](mailto:dev@appomobi.com) for support and privacy inquiries, matching [SolTempo](https://play.google.com/store/apps/details?id=com.appomobi.soltempo). Website [totipu.drawnui.net](https://totipu.drawnui.net/). |
| Pricing and distribution | **Free.** No ads, paid downloads, subscriptions or in-app purchases. Confirm distribution countries. |
| Audience | Confirm intended ages. If designed for children aged 6–12, select 6–8 and 9–12. Add teen or adult groups only if deliberately designed for them. No under-6 assumption. Review Families requirements before submitting. |
| Privacy policy | [https://appomobi.com/privacy/en](https://appomobi.com/privacy/en) as on SolTempo. [Android notice](privacy/index.html) is included for comparison. **Review before submission.** Shared policy describes collection of names, phone numbers, emails and birth dates. TOTIPU does not collect those data. Clarify applicability for TOTIPU before attesting to Data safety. |
| Review access | All functionality available offline. No account, paywall, subscription or login credentials. |

## 2. Upload listing assets

Use `art/icon.png` for Google Play icon only. It is a full-square 512 × 512 RGBA PNG. Use `art/feature.jpg` for 1024 × 500 feature graphic in every locale. Artwork spells only brand name. Keep default crops where possible.

Each `listings/<locale>/` folder includes title, short and full descriptions, release notes, feature and screenshot alt text, and three ordered screenshot sets. Upload in numeric order. Do not upload review sheet, entire ZIP or sample APK as artwork.

| Folder | Images per language | Size |
| --- | ---: | --- |
| phone | 6 | 1080 × 1920 |
| tablet-7 | 4 | 1920 × 1080 |
| tablet-10 | 4 | 2560 × 1440 |

Screenshots come from current Rust/Skia game renderer using mobile controls and sample board states, without captions or device frames. They are offscreen renders, not photos or hardware captures. Review on Android before launch. Video is optional and omitted. No TV, Wear, Auto, XR or dedicated foldable gallery is included.

Use [release-notes.txt](release-notes.txt) in release editor for all six languages. Confirm locale tags match enabled listing languages. Review localized copy with fluent speakers before publishing.

## 3. Complete App content

Draft answers reflect inspected build only. Console declarations remain publisher responsibility.

- **Ads** — No. Gems are earned from finishing puzzles and spent on hints. No purchase, exchange for money or random paid rewards.
- **Data safety** — Proposed answer is no collection or sharing of user data. No INTERNET permission, advertising ID, location, contacts, microphone or camera permission in merged manifest. No ad, analytics or crash-reporting SDK identified. Local game settings, progress, gems and hints persist in app-private files. Android backup or device transfer may apply. Confirm against final distributed build and any other active tracks before attesting.
- **App access and deletion** — No accounts or sign-in. Local progress can be removed by clearing app storage. See Settings → Privacy policy within Android app. Support contact is dev@appomobi.com. Confirm handling of voluntary support email outside app.
- **Content rating** — Complete IARC questionnaire as a game. Gameplay is solo word tracing, with no chat, user-generated content, gambling, violent scenes, sexual content, unrestricted browsing or purchases. Check all word lists and answer actual prompts. Google assigns ratings. No rating is claimed here.
- **Children** — If including children, review all SDKs, visual assets, word lists, privacy practices and age suitability under Families policy. No Teacher Approved designation is claimed.
- **Other declarations** — Game has no financial, health, government, news, generative AI or advertising ID functionality. Answer any additional Console prompts for actual app and account.

## 4. Sign, test and roll out

1. Confirm version code 10502 is unused and package belongs to intended Play entry. Minimum Android 8.0 (API 26), target API 36, OpenGL ES 3.0 and ARM64 only. No 32-bit or x86 binaries. If code changes, rebuild and repeat checks.
2. Use matching upload key for existing Play entry. For first release configure Play App Signing and keep upload key and recovery materials securely outside source and listing folders. Unsigned AAB is not uploadable. Use JDK jarsigner interactively. Do not send credentials in chat.

```powershell
jarsigner -keystore "PATH_TO_UPLOAD_KEYSTORE" -signedjar "TOTIPU-upload.aab" "TOTIPU-1.5.2-unsigned.aab" "UPLOAD_ALIAS"
jarsigner -verify -verbose -certs "TOTIPU-upload.aab"
```

3. Upload signed bundle to internal testing first. Debug-signed test APK is for direct installation only. Check phone and tablet, rotation, cutouts, touch, audio, offline startup, saving across restart, language switching, hint rewards, privacy screen and 16 KB page-size devices. Review Play pre-launch report. Never uninstall an existing copy without preserving progress.
4. Complete store listing, content forms, contact, public policy and distribution decisions. For personal accounts created after 13 November 2023, check closed testing and production access requirements. Where applicable, maintain at least 12 opted-in testers for 14 consecutive days before applying. Do not start production rollout until approved by owner.

## Google references

- [Listing fields and support contact](https://support.google.com/googleplay/android-developer/answer/9859152?hl=en) · [Artwork and screenshot specifications](https://support.google.com/googleplay/android-developer/answer/9866151?hl=en) · [Language codes](https://support.google.com/googleplay/android-developer/answer/9844778?hl=en)
- [User data and privacy policy](https://support.google.com/googleplay/android-developer/answer/10144311?hl=en) · [Data safety](https://support.google.com/googleplay/android-developer/answer/10787469?hl=en) · [Audience](https://support.google.com/googleplay/android-developer/answer/9867159?hl=en) · [IARC](https://support.google.com/googleplay/android-developer/answer/9898843?hl=en)
- [Signing](https://developer.android.com/studio/publish/app-signing) · [Target API](https://developer.android.com/google/play/requirements/target-sdk) · [16 KB pages](https://developer.android.com/guide/practices/page-sizes) · [Testing eligibility](https://support.google.com/googleplay/android-developer/answer/14151465?hl=en)
