# Changelog

## [0.7.1](https://github.com/muleyuck/turnray/compare/v0.7.0...v0.7.1) (2026-12-23)


### Bug Fixes

* count a Rex done older than every kept receipt as seen ([#63](https://github.com/muleyuck/turnray/issues/63)) ([a936a18](https://github.com/muleyuck/turnray/commit/a936a18a99fd682da988982a4c8917f0993ad710))
* drain an autorelease pool when reading Rex's seen receipts ([#62](https://github.com/muleyuck/turnray/issues/62)) ([93f8bcb](https://github.com/muleyuck/turnray/commit/93f8bcbff9a2d051416ffcd35a816ec7a64b2cda))

## [0.7.0](https://github.com/muleyuck/turnray/compare/v0.6.0...v0.7.0) (2026-11-29)


### Features

* keep a log file and show it from the settings ([#50](https://github.com/muleyuck/turnray/issues/50)) ([c97f9c5](https://github.com/muleyuck/turnray/commit/c97f9c5d9e9120eec28e357ea2557294323df317))


### Bug Fixes

* ignore herdr when it isn't running and show the other sources ([#48](https://github.com/muleyuck/turnray/issues/48)) ([7a19f1e](https://github.com/muleyuck/turnray/commit/7a19f1ec7297bb4d098fdc19822c6a2d5471e2c4))

## [0.6.0](https://github.com/muleyuck/turnray/compare/v0.5.0...v0.6.0) (2026-11-28)


### Features

* show a done Rex agent you have seen as idle ([#42](https://github.com/muleyuck/turnray/issues/42)) ([65416d5](https://github.com/muleyuck/turnray/commit/65416d5dedcff498615d57a8f8d76a51b943f86d))


### Bug Fixes

* size the menu bar item to the 18pt image, not 22pt ([#44](https://github.com/muleyuck/turnray/issues/44)) ([354b9d9](https://github.com/muleyuck/turnray/commit/354b9d939dc87c386b126084148cf44b070b4ec4))

## [0.5.0](https://github.com/muleyuck/turnray/compare/v0.4.0...v0.5.0) (2026-11-22)


### Features

* show Claude Code and Codex agents running in Rex ([#38](https://github.com/muleyuck/turnray/issues/38)) ([c72c7e3](https://github.com/muleyuck/turnray/commit/c72c7e352e004c42f92a9126fa7d65fdd0541be2))

## [0.4.0](https://github.com/muleyuck/turnray/compare/v0.3.0...v0.4.0) (2026-11-16)


### Features

* show Claude Code and Codex agents running in kitty ([#32](https://github.com/muleyuck/turnray/issues/32)) ([639e50d](https://github.com/muleyuck/turnray/commit/639e50d5126bb78fc2130764928f077e18a1e30f))


### Bug Fixes

* keep the tray icon pressed while the panel is open on macOS 27 ([#34](https://github.com/muleyuck/turnray/issues/34)) ([c2ae90d](https://github.com/muleyuck/turnray/commit/c2ae90d9d651adae658eb233cf5b6eb99fd60102))

## [0.3.0](https://github.com/muleyuck/turnray/compare/v0.2.0...v0.3.0) (2026-11-01)


### Features

* add Launch at login to the settings view ([#20](https://github.com/muleyuck/turnray/issues/20)) ([9899a5a](https://github.com/muleyuck/turnray/commit/9899a5a97a56c28b932d5dd352c164166287550b)), closes [#5](https://github.com/muleyuck/turnray/issues/5)
* show Claude Code sessions without herdr through a Claude Code plugin ([#23](https://github.com/muleyuck/turnray/issues/23)) ([4499921](https://github.com/muleyuck/turnray/commit/4499921d6c955f1a91e389ced99b10ca05654488))
* show Codex sessions without herdr through a Codex plugin ([#26](https://github.com/muleyuck/turnray/issues/26)) ([77784e5](https://github.com/muleyuck/turnray/commit/77784e532b0df38432e2cea14493ccaa57e7b5a5))


### Bug Fixes

* draw the menu bar icon at 18pt again ([#27](https://github.com/muleyuck/turnray/issues/27)) ([fd1d464](https://github.com/muleyuck/turnray/commit/fd1d4647bd5455d559c5a7de47b7d646a813a8c4))

## [0.2.0](https://github.com/muleyuck/turnray/compare/v0.1.1...v0.2.0) (2026-10-10)


### Features

* hang the panel from the icon's left edge, without an arrow ([772d891](https://github.com/muleyuck/turnray/commit/772d89133523ea1a12e32c35a21eba18ba45fac5))
* reorder priority in a settings view inside the panel ([22e5d79](https://github.com/muleyuck/turnray/commit/22e5d79917fd72b98bd97171022e25cfc72bbdf7))
* show the agent list in a display-only panel instead of a menu ([66013cf](https://github.com/muleyuck/turnray/commit/66013cf4a978d8c43b7391124dc3bdc4aa4017cf))
* work out the panel's and the settings menu's content in ui.rs ([701af1a](https://github.com/muleyuck/turnray/commit/701af1ad9f5853382f58655ec7137fd194fa7992))


### Bug Fixes

* draw the working badge as a progress ring so it reads as in progress ([47273b6](https://github.com/muleyuck/turnray/commit/47273b609b62d52570500e2e39e7b97fca660f7f))
* open the panel without bringing turnray to the front ([4786fb4](https://github.com/muleyuck/turnray/commit/4786fb4eceb14632af53a52e146e297db7bed763))
* show a back arrow on the settings view, and widen the arrows' targets ([109d7fe](https://github.com/muleyuck/turnray/commit/109d7fea7f5ace13a7f795f4afa4b4cd71f62f36))

## [0.1.1](https://github.com/muleyuck/turnray/compare/v0.1.0...v0.1.1) (2026-10-07)


### Bug Fixes

* keep herdr output from reshaping or flooding the menu ([3f66a2e](https://github.com/muleyuck/turnray/commit/3f66a2e79ae3fe9858718f8fb1970153027b2d5a))

## 0.1.0 (2026-10-05)


### Features

* add status icons, digits and runtime image composition ([3a7f4f9](https://github.com/muleyuck/turnray/commit/3a7f4f9c40c693a293732dac09850de2093c92b5))
* build a universal turnray.app with make app ([76876a3](https://github.com/muleyuck/turnray/commit/76876a3f38161ab1314eaf4befbf85ba28591628))
* keep the tray item and its menu on show with no agents ([a1f9f64](https://github.com/muleyuck/turnray/commit/a1f9f647b61a88ef8d0ec635e45225b407f92dcc))
* name the executable turnray ([5541acc](https://github.com/muleyuck/turnray/commit/5541accf153151cb5ca7e560aba2faf54cf94cda))
* redesign the status icons around a new app mark ([8f8eeae](https://github.com/muleyuck/turnray/commit/8f8eeae6580581e9c2df24594bf4f94d41e62136))
* show herdr agent statuses in the menu bar with simple and full styles ([c44955e](https://github.com/muleyuck/turnray/commit/c44955e575a981c512dd46c9db89b2cd1b5d41e2))


### Bug Fixes

* harden herdr process handling and tray menu edge cases ([e144c7f](https://github.com/muleyuck/turnray/commit/e144c7f2981a6073582dd2d708e73a3e000e197f))
