# Changelog

All notable changes to this project are recorded here.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html)
over the lab crates' public APIs (this is a test bed; the promise is nominal).

## [0.29.4](https://github.com/monumental-archive/release-lab/compare/v0.29.3...v0.29.4) - 2027-01-02

### Fixed

- the container image and the binary archives hold the licence text of mimalloc 3.7.3, which is compiled into the program. ([#574](https://github.com/monumental-archive/release-lab/pull/574))

### Documentation

- say the gate mutates what a change touches ([#483](https://github.com/monumental-archive/release-lab/pull/483))
- note the stack probe in the readme ([#494](https://github.com/monumental-archive/release-lab/pull/494))
- note the stack probe in the trigger note ([#495](https://github.com/monumental-archive/release-lab/pull/495))
- add stack probe note 1 ([#497](https://github.com/monumental-archive/release-lab/pull/497))
- add stack probe note 2 ([#498](https://github.com/monumental-archive/release-lab/pull/498))
- add stack probe note 3 ([#499](https://github.com/monumental-archive/release-lab/pull/499))
- add stack probe mid note 1 ([#502](https://github.com/monumental-archive/release-lab/pull/502))
- add stack probe mid note 2 ([#503](https://github.com/monumental-archive/release-lab/pull/503))
- add stack probe mid note 3 ([#504](https://github.com/monumental-archive/release-lab/pull/504))
- add stack probe bot note 1 ([#506](https://github.com/monumental-archive/release-lab/pull/506))
- add stack probe bot note 2 ([#507](https://github.com/monumental-archive/release-lab/pull/507))
- add stack probe bot note 3 ([#508](https://github.com/monumental-archive/release-lab/pull/508))
- add stack probe big note 1 ([#529](https://github.com/monumental-archive/release-lab/pull/529))
- add stack probe big note 2 ([#530](https://github.com/monumental-archive/release-lab/pull/530))
- add stack probe big note 3 ([#531](https://github.com/monumental-archive/release-lab/pull/531))
- add stack probe big note 4 ([#532](https://github.com/monumental-archive/release-lab/pull/532))
- add stack probe big note 5 ([#533](https://github.com/monumental-archive/release-lab/pull/533))
- add stack probe big note 6 ([#534](https://github.com/monumental-archive/release-lab/pull/534))
- add stack probe big note 7 ([#535](https://github.com/monumental-archive/release-lab/pull/535))
- add stack probe reb note 1 ([#526](https://github.com/monumental-archive/release-lab/pull/526))
- add stack probe reb note 2 ([#527](https://github.com/monumental-archive/release-lab/pull/527))

### Dependencies

- lock file maintenance ([#463](https://github.com/monumental-archive/release-lab/pull/463), [#546](https://github.com/monumental-archive/release-lab/pull/546), [#549](https://github.com/monumental-archive/release-lab/pull/549))
- the container image holds the licence texts of the program and of what is compiled into it, under `/usr/share/licenses/release-lab/`. It held none before. The Postgres extension's archives and images hold theirs too. ([#562](https://github.com/monumental-archive/release-lab/pull/562))
- update mimalloc to 3.0 ([#568](https://github.com/monumental-archive/release-lab/pull/568))

## [0.29.3](https://github.com/monumental-archive/release-lab/compare/v0.29.2...v0.29.3) - 2026-12-18

### Build

- regenerate mise.lock to what mise lock writes today ([#451](https://github.com/monumental-archive/release-lab/pull/451))

### Dependencies

- update github/codeql-action to v4.39.6 ([#454](https://github.com/monumental-archive/release-lab/pull/454))

## [0.29.2](https://github.com/monumental-archive/release-lab/compare/v0.29.1...v0.29.2) - 2026-12-14

### Fixed

- lock file maintenance ([#448](https://github.com/monumental-archive/release-lab/pull/448))
- lock file maintenance ([#450](https://github.com/monumental-archive/release-lab/pull/450))

### CI

- run the tests under cargo-nextest, doctests as test:doc ([#440](https://github.com/monumental-archive/release-lab/pull/440))

### Dependencies

- update node to 26.15.0 ([#447](https://github.com/monumental-archive/release-lab/pull/447))

## [0.29.1](https://github.com/monumental-archive/release-lab/compare/v0.29.0...v0.29.1) - 2026-12-07

### Fixed

- lock file maintenance ([#413](https://github.com/monumental-archive/release-lab/pull/413))
- state the mise ceiling and update canon to v1.81.1 ([#423](https://github.com/monumental-archive/release-lab/pull/423))
- lock file maintenance ([#439](https://github.com/monumental-archive/release-lab/pull/439))

### Documentation

- point a new CLAUDE.md at the org's code standard ([#422](https://github.com/monumental-archive/release-lab/pull/422))

### Dependencies

- update ossf/scorecard-action to v2.6.0 ([#407](https://github.com/monumental-archive/release-lab/pull/407))
- update github/codeql-action to v4.39.4 ([#410](https://github.com/monumental-archive/release-lab/pull/410))
- update github/codeql-action to v4.39.5 ([#415](https://github.com/monumental-archive/release-lab/pull/415))
- update cargo-auditable to v0.7.8 ([#417](https://github.com/monumental-archive/release-lab/pull/417))
- update rust to 1.100.1 ([#419](https://github.com/monumental-archive/release-lab/pull/419))
- update node to 26.14.0 ([#431](https://github.com/monumental-archive/release-lab/pull/431))

## [0.29.0](https://github.com/monumental-archive/release-lab/compare/v0.28.5...v0.29.0) - 2026-11-23

### Added

- build for Postgres 19 ([#394](https://github.com/monumental-archive/release-lab/pull/394))

### Fixed

- update url to 2.5.9 (#386) ([#387](https://github.com/monumental-archive/release-lab/pull/387))
- lock file maintenance ([#391](https://github.com/monumental-archive/release-lab/pull/391))
- hold the fuzz crate to clippy, msrv and deny ([#389](https://github.com/monumental-archive/release-lab/pull/389))
- update pgrx to 0.20.1 ([#393](https://github.com/monumental-archive/release-lab/pull/393))
- lock file maintenance ([#395](https://github.com/monumental-archive/release-lab/pull/395))

### Testing

- kill the first mutation run's survivors ([#346](https://github.com/monumental-archive/release-lab/pull/346))
- give parse_marker a built-value oracle (#380) ([#385](https://github.com/monumental-archive/release-lab/pull/385))

### CI

- adopt the canon's rust branch-coverage floor ([#348](https://github.com/monumental-archive/release-lab/pull/348))

### Dependencies

- update postgresql-binaries to 18.7.0 ([#360](https://github.com/monumental-archive/release-lab/pull/360))
- update rust to 1.100.0 ([#355](https://github.com/monumental-archive/release-lab/pull/355))
- update postgresql-binaries ([#366](https://github.com/monumental-archive/release-lab/pull/366))

## [0.28.5](https://github.com/monumental-archive/release-lab/compare/v0.28.4...v0.28.5) - 2026-11-18

### Fixed

- update canon to v1.69.1 ([#342](https://github.com/monumental-archive/release-lab/pull/342))

### CI

- adopt the canon's weekly mutation run for rust ([#344](https://github.com/monumental-archive/release-lab/pull/344))

### Dependencies

- update node to 26.13.1 ([#337](https://github.com/monumental-archive/release-lab/pull/337))

## [0.28.4](https://github.com/monumental-archive/release-lab/compare/v0.28.3...v0.28.4) - 2026-11-16

### Fixed

- update canon to v1.68.2 ([#331](https://github.com/monumental-archive/release-lab/pull/331))

## [0.28.3](https://github.com/monumental-archive/release-lab/compare/v0.28.2...v0.28.3) - 2026-11-16

### Fixed

- update canon to v1.68.1 ([#327](https://github.com/monumental-archive/release-lab/pull/327))
- lock file maintenance ([#329](https://github.com/monumental-archive/release-lab/pull/329))

### CI

- adopt the scheduled security release ([#324](https://github.com/monumental-archive/release-lab/pull/324))

## [0.28.2](https://github.com/monumental-archive/release-lab/compare/v0.28.1...v0.28.2) - 2026-11-14

### Fixed

- lock file maintenance ([#263](https://github.com/monumental-archive/release-lab/pull/263))
- lock file maintenance ([#267](https://github.com/monumental-archive/release-lab/pull/267))
- meet the org clippy ladder in lab-pg (#265) ([#269](https://github.com/monumental-archive/release-lab/pull/269))
- lock file maintenance ([#272](https://github.com/monumental-archive/release-lab/pull/272))
- lock file maintenance ([#274](https://github.com/monumental-archive/release-lab/pull/274))
- lock file maintenance ([#275](https://github.com/monumental-archive/release-lab/pull/275))
- lock file maintenance ([#277](https://github.com/monumental-archive/release-lab/pull/277))
- lock file maintenance ([#282](https://github.com/monumental-archive/release-lab/pull/282))
- lock file maintenance ([#287](https://github.com/monumental-archive/release-lab/pull/287))
- lock file maintenance ([#289](https://github.com/monumental-archive/release-lab/pull/289))
- lock file maintenance ([#293](https://github.com/monumental-archive/release-lab/pull/293))
- lock file maintenance ([#298](https://github.com/monumental-archive/release-lab/pull/298))
- lock file maintenance ([#302](https://github.com/monumental-archive/release-lab/pull/302))
- lock file maintenance ([#307](https://github.com/monumental-archive/release-lab/pull/307))

### CI

- run the gate for the merge queue ([#310](https://github.com/monumental-archive/release-lab/pull/310))

### Dependencies

- update github/codeql-action to v4.37.8 ([#271](https://github.com/monumental-archive/release-lab/pull/271))
- update github/codeql-action to v4.37.9 ([#273](https://github.com/monumental-archive/release-lab/pull/273))
- update github/codeql-action to v4.38.0 ([#276](https://github.com/monumental-archive/release-lab/pull/276))
- update node to 24.21.0 ([#279](https://github.com/monumental-archive/release-lab/pull/279))
- update cargo:cargo-auditable to 0.7.6 ([#278](https://github.com/monumental-archive/release-lab/pull/278))
- update rust to 1.98.1 ([#280](https://github.com/monumental-archive/release-lab/pull/280))
- update github/codeql-action to v4.38.1 ([#281](https://github.com/monumental-archive/release-lab/pull/281))
- update github/codeql-action to v4.38.2 ([#283](https://github.com/monumental-archive/release-lab/pull/283))
- update cargo:cargo-pgrx to 0.19.3 ([#284](https://github.com/monumental-archive/release-lab/pull/284))
- update cargo:cargo-auditable to 0.7.7 ([#288](https://github.com/monumental-archive/release-lab/pull/288))
- update actions/upload-artifact to v7.0.2 ([#291](https://github.com/monumental-archive/release-lab/pull/291))
- update actions/download-artifact to v8.0.2 ([#290](https://github.com/monumental-archive/release-lab/pull/290))
- update github/codeql-action to v4.38.3 ([#292](https://github.com/monumental-archive/release-lab/pull/292))
- update ossf/scorecard-action to v2.5.0 ([#294](https://github.com/monumental-archive/release-lab/pull/294))
- update node to 24.22.0 ([#296](https://github.com/monumental-archive/release-lab/pull/296))
- update github/codeql-action to v4.39.0 ([#297](https://github.com/monumental-archive/release-lab/pull/297))
- update rust to 1.99.1 ([#299](https://github.com/monumental-archive/release-lab/pull/299))
- update node to 24.22.1 ([#300](https://github.com/monumental-archive/release-lab/pull/300))
- update github/codeql-action to v4.39.1 ([#301](https://github.com/monumental-archive/release-lab/pull/301))
- update node to 24.22.2 ([#303](https://github.com/monumental-archive/release-lab/pull/303))
- update aqua:rustwasm/wasm-pack to 0.15.1 ([#306](https://github.com/monumental-archive/release-lab/pull/306))
- update github/codeql-action to v4.39.2 ([#308](https://github.com/monumental-archive/release-lab/pull/308))
- update github/codeql-action to v4.39.3 ([#309](https://github.com/monumental-archive/release-lab/pull/309))
- update node to 26.13.0 ([#304](https://github.com/monumental-archive/release-lab/pull/304))
- update ubuntu to 26.04 ([#295](https://github.com/monumental-archive/release-lab/pull/295))

## [0.28.1](https://github.com/monumental-archive/release-lab/compare/v0.28.0...v0.28.1) - 2026-08-21

### Fixed

- cut the full-width release the restore did not ([#260](https://github.com/monumental-archive/release-lab/pull/260))

## [0.28.0](https://github.com/monumental-archive/release-lab/compare/v0.27.0...v0.28.0) - 2026-08-21

### Added

- cut the oci-image-only width cell (#253) ([#255](https://github.com/monumental-archive/release-lab/pull/255))

## [0.27.0](https://github.com/monumental-archive/release-lab/compare/v0.26.0...v0.27.0) - 2026-08-21

### Added

- mark the release that types subjects by target ([#247](https://github.com/monumental-archive/release-lab/pull/247))

## [0.26.0](https://github.com/monumental-archive/release-lab/compare/v0.25.4...v0.26.0) - 2026-08-20

### Added

- judge and publish this repository's own levels ([#236](https://github.com/monumental-archive/release-lab/pull/236))

## [0.25.4](https://github.com/monumental-archive/release-lab/compare/v0.25.3...v0.25.4) - 2026-08-20

### Fixed

- build and prove on canon v1.46.0 ([#228](https://github.com/monumental-archive/release-lab/pull/228))

### Dependencies

- update github/codeql-action action to v4.37.7 ([#230](https://github.com/monumental-archive/release-lab/pull/230))

## [0.25.3](https://github.com/monumental-archive/release-lab/compare/v0.25.2...v0.25.3) - 2026-08-19

### Fixed

- pin canon v1.44.3 and unbreak the extension image proof ([#223](https://github.com/monumental-archive/release-lab/pull/223))

## [0.25.2](https://github.com/monumental-archive/release-lab/compare/v0.25.1...v0.25.2) - 2026-08-19

### Fixed

- pin canon v1.44.2 and repair the reproducibility audit ([#220](https://github.com/monumental-archive/release-lab/pull/220))

## [0.25.1](https://github.com/monumental-archive/release-lab/compare/v0.25.0...v0.25.1) - 2026-08-17

### Miscellaneous

- update dependency monumental-archive/.github to v1.35.1 ([#206](https://github.com/monumental-archive/release-lab/pull/206))

### Reverted

- remove the Go fixture, restore the pre-Go shape ([#208](https://github.com/monumental-archive/release-lab/pull/208))

## [0.25.0](https://github.com/monumental-archive/release-lab/compare/v0.24.4...v0.25.0) - 2026-08-17

### Added

- conform to canon v1.30.0 — clippy, rustfmt, sanitized fuzzing ([#192](https://github.com/monumental-archive/release-lab/pull/192))
- add the Go fixture and rehearse the go-binary class ([#199](https://github.com/monumental-archive/release-lab/pull/199))
- re-add the Go fixture to witness the sbom guard ([#204](https://github.com/monumental-archive/release-lab/pull/204))

### Dependencies

- lock file maintenance ([#197](https://github.com/monumental-archive/release-lab/pull/197))

### Fixed

- name the baseline criteria as the badge app expects ([#185](https://github.com/monumental-archive/release-lab/pull/185))
- put the URL back in two URL-required justifications ([#188](https://github.com/monumental-archive/release-lab/pull/188))

### Miscellaneous

- derive .bestpractices.json from the canon's entry ([#183](https://github.com/monumental-archive/release-lab/pull/183))
- update dependency monumental-archive/.github to v1.25.0 ([#184](https://github.com/monumental-archive/release-lab/pull/184))
- wear the best-practices and REUSE badges ([#187](https://github.com/monumental-archive/release-lab/pull/187))
- update monumental-archive/signer digest to da65e70 ([#189](https://github.com/monumental-archive/release-lab/pull/189))
- move the source-attest pin to the stele emitter (v1.29.1) ([#191](https://github.com/monumental-archive/release-lab/pull/191))
- update dependency monumental-archive/.github to v1.26.2 ([#190](https://github.com/monumental-archive/release-lab/pull/190))
- update dependency monumental-archive/.github to v1.32.0 ([#194](https://github.com/monumental-archive/release-lab/pull/194))
- consume canon v1.32.1 and drop the configs it delivers ([#195](https://github.com/monumental-archive/release-lab/pull/195))
- update monumental-archive/signer digest to 87f89fc ([#196](https://github.com/monumental-archive/release-lab/pull/196))
- update monumental-archive/signer digest to d50cdb3 ([#198](https://github.com/monumental-archive/release-lab/pull/198))
- update dependency monumental-archive/.github to v1.33.1 ([#200](https://github.com/monumental-archive/release-lab/pull/200))
- update monumental-archive/signer digest to 3b69f52 ([#202](https://github.com/monumental-archive/release-lab/pull/202))
- update first-party canon ([#203](https://github.com/monumental-archive/release-lab/pull/203))

### Reverted

- remove the Go fixture, restore the pre-Go shape ([#201](https://github.com/monumental-archive/release-lab/pull/201))

## [0.24.4](https://github.com/monumental-archive/release-lab/compare/v0.24.3...v0.24.4) - 2026-08-13

### Miscellaneous

- pin canon v1.24.1 and refresh the Release PR on publish ([#179](https://github.com/monumental-archive/release-lab/pull/179))

## [0.24.3](https://github.com/monumental-archive/release-lab/compare/v0.24.2...v0.24.3) - 2026-08-13

### Miscellaneous

- update monumental-archive/signer digest to 761e2e7 ([#177](https://github.com/monumental-archive/release-lab/pull/177))

## [0.24.2](https://github.com/monumental-archive/release-lab/compare/v0.24.1...v0.24.2) - 2026-08-13

### Fixed

- grant the release stub the id-token its callee now needs ([#176](https://github.com/monumental-archive/release-lab/pull/176))

### Miscellaneous

- wire the dependency-review stub ([#172](https://github.com/monumental-archive/release-lab/pull/172))
- update monumental-archive/signer digest to 0714ab7 ([#175](https://github.com/monumental-archive/release-lab/pull/175))
- bump the canon pin to v1.23.1 and the signer to 0714ab7 ([#174](https://github.com/monumental-archive/release-lab/pull/174))

## [0.24.1](https://github.com/monumental-archive/release-lab/compare/v0.24.0...v0.24.1) - 2026-08-13

### Fixed

- untrack the fuzz build output committed with the target ([#169](https://github.com/monumental-archive/release-lab/pull/169))

### Miscellaneous

- update dependency monumental-archive/.github to v1.23.0 ([#171](https://github.com/monumental-archive/release-lab/pull/171))

## [0.24.0](https://github.com/monumental-archive/release-lab/compare/v0.23.0...v0.24.0) - 2026-08-13

### Added

- consume canon v1.22.2 ([#167](https://github.com/monumental-archive/release-lab/pull/167))

### Fixed

- serialise release runs on the workflow, not the commit ([#164](https://github.com/monumental-archive/release-lab/pull/164))

### Miscellaneous

- record the concept DOI from the first mint ([#166](https://github.com/monumental-archive/release-lab/pull/166))
- update dependency monumental-archive/.github to v1.22.2 ([#168](https://github.com/monumental-archive/release-lab/pull/168))

## [0.23.0](https://github.com/monumental-archive/release-lab/compare/v0.22.1...v0.23.0) - 2026-08-13

### Added

- adopt the derived badge block and citation ([#159](https://github.com/monumental-archive/release-lab/pull/159))
- consume canon v1.19.0 — the first real DOI path ([#160](https://github.com/monumental-archive/release-lab/pull/160))
- consume canon v1.20.0 with fuzz targets and a coverage floor ([#162](https://github.com/monumental-archive/release-lab/pull/162))

### Documentation

- describe the lab as it is, not as it was ([#152](https://github.com/monumental-archive/release-lab/pull/152))
- record the 0BSD/dual-licence difference as deliberate (#155) ([#157](https://github.com/monumental-archive/release-lab/pull/157))

### Fixed

- derive --signer-digest instead of hand-writing it ([#156](https://github.com/monumental-archive/release-lab/pull/156))

### Miscellaneous

- update monumental-archive/signer digest to 2c64eee ([#153](https://github.com/monumental-archive/release-lab/pull/153))
- update dependency monumental-archive/.github to v1.18.0 ([#158](https://github.com/monumental-archive/release-lab/pull/158))
- update first-party canon ([#161](https://github.com/monumental-archive/release-lab/pull/161))
- update dependency monumental-archive/.github to v1.21.0 ([#163](https://github.com/monumental-archive/release-lab/pull/163))

## [0.22.1](https://github.com/monumental-archive/release-lab/compare/v0.22.0...v0.22.1) - 2026-08-13

### Fixed

- build the image binary auditable, like every other rust artifact ([#150](https://github.com/monumental-archive/release-lab/pull/150))

### Miscellaneous

- update dependency monumental-archive/.github to v1.17.0 ([#149](https://github.com/monumental-archive/release-lab/pull/149))

## [0.22.0](https://github.com/monumental-archive/release-lab/compare/v0.21.1...v0.22.0) - 2026-08-13

### Added

- move the lab-cli compile out of the dockerfile (#295) ([#144](https://github.com/monumental-archive/release-lab/pull/144))

### Fixed

- pin exercise-sign's runner images to ubuntu-24.04 ([#142](https://github.com/monumental-archive/release-lab/pull/142))

### Miscellaneous

- update dependency monumental-archive/.github to v1.15.1 ([#143](https://github.com/monumental-archive/release-lab/pull/143))
- update monumental-archive/signer digest to 1a28b69 ([#146](https://github.com/monumental-archive/release-lab/pull/146))
- update dependency monumental-archive/.github to v1.16.0 ([#147](https://github.com/monumental-archive/release-lab/pull/147))
- update dependency monumental-archive/.github to v1.16.1 ([#148](https://github.com/monumental-archive/release-lab/pull/148))

## [0.21.1](https://github.com/monumental-archive/release-lab/compare/v0.21.0...v0.21.1) - 2026-08-12

### Miscellaneous

- bump every canon pin to v1.15.1 ([#137](https://github.com/monumental-archive/release-lab/pull/137))
- update monumental-archive/signer digest to e1be035 ([#138](https://github.com/monumental-archive/release-lab/pull/138))

## [0.21.0](https://github.com/monumental-archive/release-lab/compare/v0.20.1...v0.21.0) - 2026-08-12

### Added

- land the repo's licence (0BSD) ([#131](https://github.com/monumental-archive/release-lab/pull/131))
- stand up the badge surface — scorecard publishing and shields ([#133](https://github.com/monumental-archive/release-lab/pull/133))

### Miscellaneous

- update monumental-archive/signer digest to 5ca3bba ([#134](https://github.com/monumental-archive/release-lab/pull/134))
- update dependency monumental-archive/.github to v1.14.0 ([#135](https://github.com/monumental-archive/release-lab/pull/135))
- bump every canon pin to v1.15.0 ([#136](https://github.com/monumental-archive/release-lab/pull/136))

## [0.20.1](https://github.com/monumental-archive/release-lab/compare/v0.20.0...v0.20.1) - 2026-08-12

### Fixed

- record the RUSTSEC-2021-0127 decision in deny.toml ([#129](https://github.com/monumental-archive/release-lab/pull/129))

## [0.20.0](https://github.com/monumental-archive/release-lab/compare/v0.19.0...v0.20.0) - 2026-08-12

### Added

- exercise the v1.13.0 verdict machinery at full width ([#126](https://github.com/monumental-archive/release-lab/pull/126))

### Miscellaneous

- update monumental-archive/.github to v1.13.0 ([#125](https://github.com/monumental-archive/release-lab/pull/125))
- update dependency monumental-archive/.github to v1.13.0 ([#127](https://github.com/monumental-archive/release-lab/pull/127))

## [0.19.0](https://github.com/monumental-archive/release-lab/compare/v0.18.3...v0.19.0) - 2026-08-12

### Added

- reserve the source-signing identity with the inert stub ([#109](https://github.com/monumental-archive/release-lab/pull/109))
- activate the source-track emitter (canon v1.9.0) ([#111](https://github.com/monumental-archive/release-lab/pull/111))
- take the two-stage source emitter, measuring the ambient token ([#119](https://github.com/monumental-archive/release-lab/pull/119))
- give the claims job its scoped read token ([#121](https://github.com/monumental-archive/release-lab/pull/121))

### Dependencies

- update monumental-archive/signer digest to b05fe88 ([#112](https://github.com/monumental-archive/release-lab/pull/112))
- update dependency monumental-archive/.github to v1.8.0 ([#113](https://github.com/monumental-archive/release-lab/pull/113))
- update dependency monumental-archive/.github to v1.9.0 ([#114](https://github.com/monumental-archive/release-lab/pull/114))
- update dependency monumental-archive/.github to v1.10.0 ([#115](https://github.com/monumental-archive/release-lab/pull/115))
- update dependency monumental-archive/.github to v1.10.1 ([#117](https://github.com/monumental-archive/release-lab/pull/117))

### Documentation

- record the founded source chain and how to verify it ([#118](https://github.com/monumental-archive/release-lab/pull/118))

### Miscellaneous

- update monumental-archive/.github to v1.11.0 ([#116](https://github.com/monumental-archive/release-lab/pull/116))
- update dependency monumental-archive/.github to v1.11.0 ([#120](https://github.com/monumental-archive/release-lab/pull/120))
- update dependency monumental-archive/.github to v1.11.1 ([#122](https://github.com/monumental-archive/release-lab/pull/122))
- update monumental-archive/signer digest to 9adecf6 ([#124](https://github.com/monumental-archive/release-lab/pull/124))
- update dependency monumental-archive/.github to v1.12.0 ([#123](https://github.com/monumental-archive/release-lab/pull/123))

## [0.18.3](https://github.com/monumental-archive/release-lab/compare/v0.18.2...v0.18.3) - 2026-08-11

### Fixed

- bump canon to v1.7.1 — pinned installer on the build legs ([#107](https://github.com/monumental-archive/release-lab/pull/107))

## [0.18.2](https://github.com/monumental-archive/release-lab/compare/v0.18.1...v0.18.2) - 2026-08-11

### Dependencies

- update dependency monumental-archive/.github to v1.6.0 ([#101](https://github.com/monumental-archive/release-lab/pull/101))
- bump canon to v1.7.0 and pin the builder stage digest ([#105](https://github.com/monumental-archive/release-lab/pull/105))

## [0.18.1](https://github.com/monumental-archive/release-lab/compare/v0.18.0...v0.18.1) - 2026-08-11

### Fixed

- bump canon pins to v1.5.3 ([#102](https://github.com/monumental-archive/release-lab/pull/102))

## [0.18.0](https://github.com/monumental-archive/release-lab/compare/v0.17.0...v0.18.0) - 2026-08-11

### Added

- adopt the dependency track ([#99](https://github.com/monumental-archive/release-lab/pull/99))

### Dependencies

- update dependency monumental-archive/.github to v1.4.1 ([#97](https://github.com/monumental-archive/release-lab/pull/97))

### Fixed

- bump canon pins to v1.5.2 ([#100](https://github.com/monumental-archive/release-lab/pull/100))

## [0.17.0](https://github.com/monumental-archive/release-lab/compare/v0.16.3...v0.17.0) - 2026-08-11

### Added

- add the oci metadata rehearsal marker ([#95](https://github.com/monumental-archive/release-lab/pull/95))

### Dependencies

- update dependency monumental-archive/.github to v1.3.2 ([#94](https://github.com/monumental-archive/release-lab/pull/94))

## [0.16.3](https://github.com/monumental-archive/release-lab/compare/v0.16.2...v0.16.3) - 2026-08-11

### Dependencies

- update dependency monumental-archive/.github to v1.2.1 ([#87](https://github.com/monumental-archive/release-lab/pull/87))
- update dependency monumental-archive/.github to v1.2.2 ([#88](https://github.com/monumental-archive/release-lab/pull/88))
- update monumental-archive/signer digest to e50552b ([#91](https://github.com/monumental-archive/release-lab/pull/91))
- update dependency monumental-archive/.github to v1.3.0 ([#92](https://github.com/monumental-archive/release-lab/pull/92))

### Miscellaneous

- seed every canon reference at v1.0.0 ([#85](https://github.com/monumental-archive/release-lab/pull/85))
- adopt canon v1.3.0 ([#89](https://github.com/monumental-archive/release-lab/pull/89))
- adopt canon v1.3.1 ([#90](https://github.com/monumental-archive/release-lab/pull/90))

## [0.16.2](https://github.com/monumental-archive/release-lab/compare/v0.16.1...v0.16.2) - 2026-08-10

### Miscellaneous

- bump the canon pins to current main ([#82](https://github.com/monumental-archive/release-lab/pull/82))

## [0.16.1](https://github.com/monumental-archive/release-lab/compare/v0.16.0...v0.16.1) - 2026-08-10

### Fixed

- add the 0.15.4 to 0.16.1 upgrade path ([#80](https://github.com/monumental-archive/release-lab/pull/80))

## [0.16.0](https://github.com/monumental-archive/release-lab/compare/v0.15.4...v0.16.0) - 2026-08-10

### Added

- attest source on every push to main ([#74](https://github.com/monumental-archive/release-lab/pull/74))

### Documentation

- record the source-track pilot in the lab charter ([#78](https://github.com/monumental-archive/release-lab/pull/78))

### Fixed

- apply both source-tool patches, downgrade softly at genesis ([#77](https://github.com/monumental-archive/release-lab/pull/77))

### Miscellaneous

- park the source-track pilot ([#79](https://github.com/monumental-archive/release-lab/pull/79))

## [0.15.4](https://github.com/monumental-archive/release-lab/compare/v0.15.3...v0.15.4) - 2026-08-10

### Fixed

- run the width proof for real across every supported major ([#72](https://github.com/monumental-archive/release-lab/pull/72))

## [0.15.3](https://github.com/monumental-archive/release-lab/compare/v0.15.2...v0.15.3) - 2026-08-10

### CI

- pass the workspace exclusion to the binary repro leg ([#69](https://github.com/monumental-archive/release-lab/pull/69))

### Fixed

- rehearse every class across every supported postgres major ([#71](https://github.com/monumental-archive/release-lab/pull/71))

## [0.15.2](https://github.com/monumental-archive/release-lab/compare/v0.15.1...v0.15.2) - 2026-08-10

### Fixed

- roll the canon pins past the tag-job token fix ([#66](https://github.com/monumental-archive/release-lab/pull/66))
- roll the canon pins past the rename-deletion fix ([#67](https://github.com/monumental-archive/release-lab/pull/67))

## [0.15.1](https://github.com/monumental-archive/release-lab/compare/v0.15.0...v0.15.1) - 2026-08-10

### Fixed

- name the upgrade path after the release that ships it ([#64](https://github.com/monumental-archive/release-lab/pull/64))

## [0.15.0](https://github.com/monumental-archive/release-lab/compare/v0.14.2...v0.15.0) - 2026-08-10

### Added

- let the extension name its version, and prove the upgrade to it ([#62](https://github.com/monumental-archive/release-lab/pull/62))

## [0.14.2](https://github.com/monumental-archive/release-lab/compare/v0.14.1...v0.14.2) - 2026-08-10

### Fixed

- carry the repository field the provenance validates ([#60](https://github.com/monumental-archive/release-lab/pull/60))

## [0.14.1](https://github.com/monumental-archive/release-lab/compare/v0.14.0...v0.14.1) - 2026-08-10

### Fixed

- pin past the npm path fix and the upgrade executor ([#58](https://github.com/monumental-archive/release-lab/pull/58))

## [0.14.0](https://github.com/monumental-archive/release-lab/compare/v0.13.3...v0.14.0) - 2026-08-10

### Added

- run the full canon — three classes, npm, images, doi ([#56](https://github.com/monumental-archive/release-lab/pull/56))

## [0.13.3](https://github.com/monumental-archive/release-lab/compare/v0.13.2...v0.13.3) - 2026-08-10

### Fixed

- pin past the unprivileged pgrx build ([#54](https://github.com/monumental-archive/release-lab/pull/54))

## [0.13.2](https://github.com/monumental-archive/release-lab/compare/v0.13.1...v0.13.2) - 2026-08-10

### Fixed

- pin past the first-publish upgrade-path guard fix ([#52](https://github.com/monumental-archive/release-lab/pull/52))

## [0.13.1](https://github.com/monumental-archive/release-lab/compare/v0.13.0...v0.13.1) - 2026-08-10

### Fixed

- actually pin cargo-pgrx ([#50](https://github.com/monumental-archive/release-lab/pull/50))

## [0.13.0](https://github.com/monumental-archive/release-lab/compare/v0.12.1...v0.13.0) - 2026-08-10

### Added

- prove the continuous archetype ([#46](https://github.com/monumental-archive/release-lab/pull/46))
- audit that releases rebuild to their published bytes ([#47](https://github.com/monumental-archive/release-lab/pull/47))
- add the pgrx extension fixture ([#49](https://github.com/monumental-archive/release-lab/pull/49))

### Dependencies

- update node.js to v24.19.0 ([#43](https://github.com/monumental-archive/release-lab/pull/43))

### Fixed

- drop the deprecated app-id input and advance the release pin ([#45](https://github.com/monumental-archive/release-lab/pull/45))

### Miscellaneous

- carry the licences the manifest already claims ([#48](https://github.com/monumental-archive/release-lab/pull/48))

## [0.12.1](https://github.com/monumental-archive/release-lab/compare/v0.12.0...v0.12.1) - 2026-08-09

### Fixed

- pin the attach layout fix ([#41](https://github.com/monumental-archive/release-lab/pull/41))

## [0.12.0](https://github.com/monumental-archive/release-lab/compare/v0.11.1...v0.12.0) - 2026-08-09

### Added

- teach lab-cli to say which architecture answered ([#39](https://github.com/monumental-archive/release-lab/pull/39))

## [0.11.1](https://github.com/monumental-archive/release-lab/compare/v0.11.0...v0.11.1) - 2026-08-09

### Fixed

- point the wasm class at the crate, not the workspace ([#37](https://github.com/monumental-archive/release-lab/pull/37))

## [0.11.0](https://github.com/monumental-archive/release-lab/compare/v0.10.2...v0.11.0) - 2026-08-09

### Added

- rehearse the rust-binary and wasm-npm classes ([#35](https://github.com/monumental-archive/release-lab/pull/35))

## [0.10.2](https://github.com/monumental-archive/release-lab/compare/v0.10.1...v0.10.2) - 2026-08-09

### Fixed

- pick up the toolbelt install in the manifest job ([#33](https://github.com/monumental-archive/release-lab/pull/33))

## [0.10.1](https://github.com/monumental-archive/release-lab/compare/v0.10.0...v0.10.1) - 2026-08-09

### Fixed

- pick up the container-driver builder fix ([#31](https://github.com/monumental-archive/release-lab/pull/31))

## [0.10.0](https://github.com/monumental-archive/release-lab/compare/v0.9.1...v0.10.0) - 2026-08-09

### Added

- prove the image class against a real registry ([#29](https://github.com/monumental-archive/release-lab/pull/29))

## [0.9.1](https://github.com/monumental-archive/release-lab/compare/v0.9.0...v0.9.1) - 2026-08-09

### Fixed

- grant packages write for the oci-image class ([#27](https://github.com/monumental-archive/release-lab/pull/27))

## [0.9.0](https://github.com/monumental-archive/release-lab/compare/v0.8.0...v0.9.0) - 2026-08-09

### Added

- add a class-representative image fixture ([#23](https://github.com/monumental-archive/release-lab/pull/23))

### CI

- remove the weekly exercise until it is worth having ([#20](https://github.com/monumental-archive/release-lab/pull/20))

### Dependencies

- pin debian docker tag to 3a39a05 ([#24](https://github.com/monumental-archive/release-lab/pull/24))

### Fixed

- pick up the git-cliff auth fix and repair the changelog links ([#25](https://github.com/monumental-archive/release-lab/pull/25))
- grant contents: read to the shared release workflow ([#26](https://github.com/monumental-archive/release-lab/pull/26))

## [0.8.0](https://github.com/monumental-archive/release-lab/compare/v0.7.0...v0.8.0) - 2026-08-09

### Added

- verify the rotated app key end to end ([#19](https://github.com/monumental-archive/release-lab/pull/19))

### CI

- pin the orchestrator to main now that it is merged
- prove the release machinery weekly, not once ([#18](https://github.com/monumental-archive/release-lab/pull/18))

## [0.7.0](https://github.com/monumental-archive/release-lab/compare/v0.6.0...v0.7.0) - 2026-08-09

### Added

- bump the orchestrator pin for the fourth rehearsal

## [0.6.0](https://github.com/monumental-archive/release-lab/compare/v0.5.0...v0.6.0) - 2026-08-09

### Added

- adopt the plural classes input and retry the rehearsal

## [0.5.0](https://github.com/monumental-archive/release-lab/compare/v0.4.0...v0.5.0) - 2026-08-09

### Added

- bump the orchestrator pin and drive a second rehearsal

## [0.4.0](https://github.com/monumental-archive/release-lab/compare/v0.3.0...v0.4.0) - 2026-08-09

### Added

- call the shared publish orchestrator as a rehearsal ([#12](https://github.com/monumental-archive/release-lab/pull/12))
- add a marker constant to drive a minor bump

### CI

- exercise the signer across the repository boundary ([#10](https://github.com/monumental-archive/release-lab/pull/10))
- bump the shared release pin to pick up the sign-off fix

### Dependencies

- update dependency rust to v1.97.1 ([#8](https://github.com/monumental-archive/release-lab/pull/8))

### Miscellaneous

- adopt the org scaffold and conform the workflows ([#7](https://github.com/monumental-archive/release-lab/pull/7))
- sync the commit config with org canon ([#11](https://github.com/monumental-archive/release-lab/pull/11))

## [0.3.0](https://github.com/monumental-archive/release-lab/compare/v0.2.0...v0.3.0) - 2026-08-09

### Added

- reposition as the org release lab; record the tag-lock scenario

## [0.2.0](https://github.com/monumental-archive/release-lab/compare/v0.1.2...v0.2.0) - 2026-08-09

### Added

- conform to the org release canon

### Fixed

- pin lab actions to SHAs; ride the job_workflow_sha canon fix
- ride the git-cliff belt standup

## [0.1.2](https://github.com/monumental-archive/release-lab/compare/lab-core-v0.1.2...v0.1.2) - 2026-08-09

### Added

- an oci scenario, so the image signer has a subject

## [lab-core-v0.1.2](https://github.com/monumental-archive/release-lab/compare/lab-core-v0.1.1...lab-core-v0.1.2) - 2026-08-09

### Added

- agent leak test — bulk egress with RSS sampling
- sign through the trusted builder, verify before publishing ([#1](https://github.com/monumental-archive/release-lab/pull/1))
- drive the shared release half, and bump to 0.1.2 ([#2](https://github.com/monumental-archive/release-lab/pull/2))

### Fixed

- invoke the probe via bash (API-created files are 644)

### Testing

- A/B the mise version under block egress
- scoped rust pin driving mise's rustup backend
- bounded probe of the confirmed stall point
- four legs isolating CARGO_HOME repoint vs rustup env
- is egress enforcement a precondition for the stall?

## [lab-core-v0.1.1](https://github.com/monumental-archive/release-lab/compare/lab-core-v0.1.0...lab-core-v0.1.1) - 2026-08-08

### Added

- canary-hang repro — hardened vs control probe jobs
- OOM repro — publish-job preamble with memory sampling
- oom-repro runs edtf's real packaging/wasm/sbom steps with sampling
- split phase2 into assemble + finish with attested-state hand-off

### Fixed

- oom-repro heavy steps need VERSION set

### Miscellaneous

- bump to 0.1.1 for the tail-split rehearsal

## [lab-core-v0.1.0](https://github.com/monumental-archive/release-lab/releases/tag/lab-core-v0.1.0) - 2026-08-08

### Added

- release-half test bed — stub artifacts, real GitHub APIs
