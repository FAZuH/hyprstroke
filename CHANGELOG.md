## [0.1.2](https://github.com/FAZuH/hyprstroke/compare/v0.1.1...v0.1.2) (2026-12-11)


### Bug Fixes

* **config:** reject non-finite float values and render them faithfully ([80fe69e](https://github.com/FAZuH/hyprstroke/commit/80fe69ec5aa058559a48ed618ee104903b7c3b73))
* **key:** normalize KEY_ aliases for modifiers and named keys ([20bf221](https://github.com/FAZuH/hyprstroke/commit/20bf2217e991ad8fbdd458f362309d814733b951))
* **proto:** reject oversized frames on encode and error on partial headers ([a0eb1c9](https://github.com/FAZuH/hyprstroke/commit/a0eb1c9370c473818b0512528b4462d0525ad866))
* **sizing:** keep derived overlay size finite and positive ([3d49422](https://github.com/FAZuH/hyprstroke/commit/3d49422dbf459deeeddefbd3290bfe7fbf59dd1b))
* **state:** reset repeat_count when a chord relabels a shown key ([611405a](https://github.com/FAZuH/hyprstroke/commit/611405a51766e45ffabb2f2b46b8d6088ff5aa56))
* **view:** fall back to default opacity values for non-finite config floats ([c499aae](https://github.com/FAZuH/hyprstroke/commit/c499aaec01f47baeb2d167520f282d9dbb419a4e))

## [0.1.1](https://github.com/FAZuH/hyprstroke/compare/v0.1.0...v0.1.1) (2026-12-10)


### ⚠ BREAKING CHANGES

* **tray:** `hyprstroke tray` now starts the installed user service
instead of launching a standalone tray process.

[no ci]
* **install:** `hyprstroke install --uninstall` was removed; use `hyprstroke uninstall`.

### Features

* add config CLI and user autostart unit ([2e7a4d4](https://github.com/FAZuH/hyprstroke/commit/2e7a4d43ff5391b2923e6a0f281076f70dcaeaf8))
* add system tray command ([dbceece](https://github.com/FAZuH/hyprstroke/commit/dbceece7c1875c5160df8cbd0c9634ddf9d6ee7c))
* **install:** make uninstall a standalone command ([a613e93](https://github.com/FAZuH/hyprstroke/commit/a613e93aa7b41cb0c24ded47ef7dd109af593867))
* **tray:** add settings, overlay toggle and quit actions ([5a472dc](https://github.com/FAZuH/hyprstroke/commit/5a472dc1040d7c8d5182eec1cb5d09514ba07508))

## [0.1.0](https://github.com/FAZuH/hyprstroke/compare/9504599ac5dfeb30935bc93f3654319b90ee050e...v0.1.0) (2026-12-08)


### Features

* add the install command ([c5a84f6](https://github.com/FAZuH/hyprstroke/commit/c5a84f60d20ab6585ba3e653dc79c64e8522e525))
* extend the uninstall command ([ffadd08](https://github.com/FAZuH/hyprstroke/commit/ffadd08239f8db1346464841309d9345cc1f83fa))
* import hyprstroke keystroke visualizer ([9504599](https://github.com/FAZuH/hyprstroke/commit/9504599ac5dfeb30935bc93f3654319b90ee050e))

