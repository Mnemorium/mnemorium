## [0.40.7](https://github.com/Mnemorium/mnemorium/compare/v0.40.6...v0.40.7) (2026-11-30)

### Bug Fixes

* **spec:** correct the specification drift and prove every changed scenario ([#444](https://github.com/Mnemorium/mnemorium/issues/444)) ([0539b01](https://github.com/Mnemorium/mnemorium/commit/0539b01dace935b3f6967ae980378d29d3ea46b3))

## [0.40.6](https://github.com/Mnemorium/mnemorium/compare/v0.40.5...v0.40.6) (2026-11-29)

### Bug Fixes

* **domain:** reject NUL and overlong upload file names ([#443](https://github.com/Mnemorium/mnemorium/issues/443)) ([ec4482a](https://github.com/Mnemorium/mnemorium/commit/ec4482a8ae564fda3a5707c2a276a0a20db1a240))

## [0.40.5](https://github.com/Mnemorium/mnemorium/compare/v0.40.4...v0.40.5) (2026-11-29)

### Bug Fixes

* **api:** reject a chunk whose declared total contradicts the session ([#442](https://github.com/Mnemorium/mnemorium/issues/442)) ([d59e78d](https://github.com/Mnemorium/mnemorium/commit/d59e78dd4527a2b366317a8f4ee1b226807e899a))

## [0.40.4](https://github.com/Mnemorium/mnemorium/compare/v0.40.3...v0.40.4) (2026-11-29)

### Bug Fixes

* **api:** reject a DENY effect on the share endpoint ([#441](https://github.com/Mnemorium/mnemorium/issues/441)) ([56630a6](https://github.com/Mnemorium/mnemorium/commit/56630a6abddf80f91ed185a7fb518f21c5527e87))

## [0.40.3](https://github.com/Mnemorium/mnemorium/compare/v0.40.2...v0.40.3) (2026-11-28)

### Bug Fixes

* **authorization:** read assets only through their holder ([#437](https://github.com/Mnemorium/mnemorium/issues/437)) ([104d31b](https://github.com/Mnemorium/mnemorium/commit/104d31ba751315eefa9d250440e76412c1dc570f))

## [0.40.2](https://github.com/Mnemorium/mnemorium/compare/v0.40.1...v0.40.2) (2026-11-28)

### Bug Fixes

* **performance:** log in with the identifier field ([ff29b05](https://github.com/Mnemorium/mnemorium/commit/ff29b0529fddf51801c97e7bc2f560b71675eabb))

## [0.40.1](https://github.com/Mnemorium/mnemorium/compare/v0.40.0...v0.40.1) (2026-11-28)

### Bug Fixes

* **persistence:** reject non-finite media measurements ([#433](https://github.com/Mnemorium/mnemorium/issues/433)) ([6869d0a](https://github.com/Mnemorium/mnemorium/commit/6869d0a7d7a95c442725bfab85fcce1d8d0b5b89))

### Reverts

* **config:** restore the traceability template in language stats ([be14f50](https://github.com/Mnemorium/mnemorium/commit/be14f504efd7bbd534256693a49dec7e1ba75bf2))

## [0.40.0](https://github.com/Mnemorium/mnemorium/compare/v0.39.3...v0.40.0) (2026-11-27)

### Features

* **application:** bootstrap the Root Admin with a one-time setup token ([#428](https://github.com/Mnemorium/mnemorium/issues/428)) ([191241b](https://github.com/Mnemorium/mnemorium/commit/191241bde514a3ce85be5e32ded518a4e33f0d2b))

## [0.39.3](https://github.com/Mnemorium/mnemorium/compare/v0.39.2...v0.39.3) (2026-11-25)

### Bug Fixes

* **application:** prove cover art and keep removed gallery files addressable ([#425](https://github.com/Mnemorium/mnemorium/issues/425)) ([4222ce1](https://github.com/Mnemorium/mnemorium/commit/4222ce167a9e949463ad9758e5c641e027503a1e))

## [0.39.2](https://github.com/Mnemorium/mnemorium/compare/v0.39.1...v0.39.2) (2026-11-20)

### Bug Fixes

* **api:** publish a precise contract and clean fuzz fixtures ([#420](https://github.com/Mnemorium/mnemorium/issues/420)) ([7dc7d6e](https://github.com/Mnemorium/mnemorium/commit/7dc7d6e5c9b9e71ad66b9c8dbc2500c38596da4f))

## [0.39.1](https://github.com/Mnemorium/mnemorium/compare/v0.39.0...v0.39.1) (2026-11-15)

### Performance Improvements

* **persistence:** batch listing authorization and count the page, not the library ([#417](https://github.com/Mnemorium/mnemorium/issues/417)) ([bcc1391](https://github.com/Mnemorium/mnemorium/commit/bcc1391dbf59a6d452a654b0f667e28eeccf4825))

## [0.39.0](https://github.com/Mnemorium/mnemorium/compare/v0.38.0...v0.39.0) (2026-11-14)

### Features

* **api:** replace permission scopes with the resource-and-grant engine ([#410](https://github.com/Mnemorium/mnemorium/issues/410)) ([5a5b399](https://github.com/Mnemorium/mnemorium/commit/5a5b399cb27c59718770c3491c9713dfb2a95fcb))

## [0.38.0](https://github.com/Mnemorium/mnemorium/compare/v0.37.0...v0.38.0) (2026-11-10)

### Features

* **application:** delete user accounts ([#409](https://github.com/Mnemorium/mnemorium/issues/409)) ([163f21b](https://github.com/Mnemorium/mnemorium/commit/163f21bc12b4c0385e9483aa8b693dee46b2cdcf))

## [0.37.0](https://github.com/Mnemorium/mnemorium/compare/v0.36.0...v0.37.0) (2026-11-09)

### Features

* **api:** finalise asset retrieval ([#402](https://github.com/Mnemorium/mnemorium/issues/402)) ([d717226](https://github.com/Mnemorium/mnemorium/commit/d71722637097590376912ca350c8fa6930b48c45))

## [0.36.0](https://github.com/Mnemorium/mnemorium/compare/v0.35.0...v0.36.0) (2026-11-08)

### Features

* **api:** harden request validation and add API fuzzing ([#401](https://github.com/Mnemorium/mnemorium/issues/401)) ([6ae70ee](https://github.com/Mnemorium/mnemorium/commit/6ae70eedd6ad572e67564c5a73ed9d97af6dc822))

## [0.35.0](https://github.com/Mnemorium/mnemorium/compare/v0.34.0...v0.35.0) (2026-11-07)

### Features

* **api:** complete the upload lifecycle ([#398](https://github.com/Mnemorium/mnemorium/issues/398)) ([1fe0932](https://github.com/Mnemorium/mnemorium/commit/1fe09324657bde5b0c1a2ccbe5c156470f9903c6))

## [0.34.0](https://github.com/Mnemorium/mnemorium/compare/v0.33.0...v0.34.0) (2026-11-06)

### Features

* **api:** write video metadata ([#396](https://github.com/Mnemorium/mnemorium/issues/396)) ([77f29b6](https://github.com/Mnemorium/mnemorium/commit/77f29b6d6103dd96ef33f1d6e0f5a4bc2fcc39cd))

## [0.33.0](https://github.com/Mnemorium/mnemorium/compare/v0.32.0...v0.33.0) (2026-11-04)

### Features

* **api:** write music album, medium and track metadata ([#391](https://github.com/Mnemorium/mnemorium/issues/391)) ([42886e7](https://github.com/Mnemorium/mnemorium/commit/42886e79b67c7b02b354a9182d7ff65fe06a63ee))

## [0.32.0](https://github.com/Mnemorium/mnemorium/compare/v0.31.1...v0.32.0) (2026-11-03)

### Features

* **api:** add the music group resource ([#388](https://github.com/Mnemorium/mnemorium/issues/388)) ([001b6f2](https://github.com/Mnemorium/mnemorium/commit/001b6f2ccc0e172b26c8300a2663b57f9dbcf689))

## [0.31.1](https://github.com/Mnemorium/mnemorium/compare/v0.31.0...v0.31.1) (2026-11-03)

### Performance Improvements

* **devops:** batch scanner work and run rule checks in parallel ([#387](https://github.com/Mnemorium/mnemorium/issues/387)) ([67336a0](https://github.com/Mnemorium/mnemorium/commit/67336a0095a35f8a1b4615d9974d7ab056d36321))

## [0.31.0](https://github.com/Mnemorium/mnemorium/compare/v0.30.0...v0.31.0) (2026-11-03)

### Features

* **api:** expose music identification over the HTTP API ([#383](https://github.com/Mnemorium/mnemorium/issues/383)) ([5b3a530](https://github.com/Mnemorium/mnemorium/commit/5b3a530f555ebbc994f6feecf45f2aa4be726a50))

## [0.30.0](https://github.com/Mnemorium/mnemorium/compare/v0.29.0...v0.30.0) (2026-11-02)

### Features

* **persistence:** extend the music catalogue schema ([#380](https://github.com/Mnemorium/mnemorium/issues/380)) ([78100ff](https://github.com/Mnemorium/mnemorium/commit/78100ff380a9f8729a8029dd1cbd9cfaa3166647))

## [0.29.0](https://github.com/Mnemorium/mnemorium/compare/v0.28.1...v0.29.0) (2026-11-02)

### Features

* **domain:** add library.manage permission action ([#377](https://github.com/Mnemorium/mnemorium/issues/377)) ([9a8a26e](https://github.com/Mnemorium/mnemorium/commit/9a8a26e6c6d1e48171c09e374987c6c27da15e5a))

## [0.28.1](https://github.com/Mnemorium/mnemorium/compare/v0.28.0...v0.28.1) (2026-11-01)

### Bug Fixes

* **persistence:** open writing units of work with BEGIN IMMEDIATE ([#376](https://github.com/Mnemorium/mnemorium/issues/376)) ([6b58d4e](https://github.com/Mnemorium/mnemorium/commit/6b58d4e915d561b4aa3869521b03464c5a0d4480))

## [0.28.0](https://github.com/Mnemorium/mnemorium/compare/v0.27.0...v0.28.0) (2026-10-31)

### Features

* **domain:** add music identification ([#368](https://github.com/Mnemorium/mnemorium/issues/368)) ([e61d3e2](https://github.com/Mnemorium/mnemorium/commit/e61d3e21db0c4e2ba6d095d9352cd7a5254d2665))

## [0.27.0](https://github.com/Mnemorium/mnemorium/compare/v0.26.0...v0.27.0) (2026-10-30)

### Features

* **application:** identify video metadata from media names ([#365](https://github.com/Mnemorium/mnemorium/issues/365)) ([b2834f9](https://github.com/Mnemorium/mnemorium/commit/b2834f9035475be2d109bc5b324c55d1400d17ad))

## [0.26.0](https://github.com/Mnemorium/mnemorium/compare/v0.25.0...v0.26.0) (2026-10-29)

### Features

* **application:** ingest media from mount ([#364](https://github.com/Mnemorium/mnemorium/issues/364)) ([0087e52](https://github.com/Mnemorium/mnemorium/commit/0087e524f8cd6fc23ca0e9148670732d4babde18))

## [0.25.0](https://github.com/Mnemorium/mnemorium/compare/v0.24.0...v0.25.0) (2026-10-28)

### Features

* **application:** add permission authorization ([#361](https://github.com/Mnemorium/mnemorium/issues/361)) ([c6fea92](https://github.com/Mnemorium/mnemorium/commit/c6fea922f7cbf4d190e700f4c322b8450c7ceafb))

## [0.24.0](https://github.com/Mnemorium/mnemorium/compare/v0.23.1...v0.24.0) (2026-10-27)

### Features

* **api:** add cover art to library resources ([#350](https://github.com/Mnemorium/mnemorium/issues/350)) ([e0b4f6c](https://github.com/Mnemorium/mnemorium/commit/e0b4f6c1818cdf51b0b0aba0ebc5da7257a883f8))

## [0.23.1](https://github.com/Mnemorium/mnemorium/compare/v0.23.0...v0.23.1) (2026-10-27)

### Bug Fixes

* **infrastructure:** isolate the media probe stub write from concurrent forks ([#343](https://github.com/Mnemorium/mnemorium/issues/343)) ([a8159fd](https://github.com/Mnemorium/mnemorium/commit/a8159fd55d58814a4759fa9a54e0351a7b0e38d0))

## [0.23.0](https://github.com/Mnemorium/mnemorium/compare/v0.22.2...v0.23.0) (2026-10-27)

### Features

* **api:** browse movies and series ([#339](https://github.com/Mnemorium/mnemorium/issues/339)) ([a6d4c0f](https://github.com/Mnemorium/mnemorium/commit/a6d4c0f0924b18d74ed22c11906d8bcfb41eb9d8))

## [0.22.2](https://github.com/Mnemorium/mnemorium/compare/v0.22.1...v0.22.2) (2026-10-27)

### Bug Fixes

* **persistence:** constrain the video duration ([#337](https://github.com/Mnemorium/mnemorium/issues/337)) ([42d563c](https://github.com/Mnemorium/mnemorium/commit/42d563cce632c09914e1403feae565930514bad7))

## [0.22.1](https://github.com/Mnemorium/mnemorium/compare/v0.22.0...v0.22.1) (2026-10-27)

### Bug Fixes

* **api:** describe the malformed query string on the library listings ([#332](https://github.com/Mnemorium/mnemorium/issues/332)) ([e507a38](https://github.com/Mnemorium/mnemorium/commit/e507a384d42c73785e92f176ad4436a01777282e))

## [0.22.0](https://github.com/Mnemorium/mnemorium/compare/v0.21.1...v0.22.0) (2026-10-26)

### Features

* **application:** separate the instance identity from the configuration ([#315](https://github.com/Mnemorium/mnemorium/issues/315)) ([4fc3391](https://github.com/Mnemorium/mnemorium/commit/4fc3391a5d60e091d6af2b63df7b754fb190dda4))

## [0.21.1](https://github.com/Mnemorium/mnemorium/compare/v0.21.0...v0.21.1) (2026-10-22)

### Bug Fixes

* **development:** rework use case that came with some change ([#309](https://github.com/Mnemorium/mnemorium/issues/309)) ([63f28bb](https://github.com/Mnemorium/mnemorium/commit/63f28bb627b9bc5ad06e193d9fb1da628bf8d533))

## [0.21.0](https://github.com/Mnemorium/mnemorium/compare/v0.20.0...v0.21.0) (2026-10-21)

### Features

* **api:** manage music playlists ([#307](https://github.com/Mnemorium/mnemorium/issues/307)) ([4dde2bc](https://github.com/Mnemorium/mnemorium/commit/4dde2bc1a5d7eb204805856521b435bf3e2b9766))

## [0.20.0](https://github.com/Mnemorium/mnemorium/compare/v0.19.4...v0.20.0) (2026-10-18)

### Features

* **api:** browse music albums ([#295](https://github.com/Mnemorium/mnemorium/issues/295)) ([4ba80a1](https://github.com/Mnemorium/mnemorium/commit/4ba80a116cab01595d7e249e39a2dad6a293c730))

## [0.19.4](https://github.com/Mnemorium/mnemorium/compare/v0.19.3...v0.19.4) (2026-10-17)

### Bug Fixes

* **api:** return 422 for missing and value-failing chunk headers ([#300](https://github.com/Mnemorium/mnemorium/issues/300)) ([ab9ac7a](https://github.com/Mnemorium/mnemorium/commit/ab9ac7aaf3c606c611d0c59e256170241c471f6f))

## [0.19.3](https://github.com/Mnemorium/mnemorium/compare/v0.19.2...v0.19.3) (2026-10-17)

### Bug Fixes

* **api:** unify the medium rejection and enforce the list filters ([#292](https://github.com/Mnemorium/mnemorium/issues/292)) ([6f0a2c4](https://github.com/Mnemorium/mnemorium/commit/6f0a2c4b49f49550ec4cc29cea6ea184950c1917))

## [0.19.2](https://github.com/Mnemorium/mnemorium/compare/v0.19.1...v0.19.2) (2026-10-17)

### Bug Fixes

* **api:** classify the get_user_list query rejection ([#284](https://github.com/Mnemorium/mnemorium/issues/284)) ([853d057](https://github.com/Mnemorium/mnemorium/commit/853d0576e8a936266e56ba7121e0dd60e19cbac4))
* **api:** route unclassified JSON rejection to a server fault ([#285](https://github.com/Mnemorium/mnemorium/issues/285)) ([a3ecdf9](https://github.com/Mnemorium/mnemorium/commit/a3ecdf9062d1257301d9ea79f3be3208c8cc3ff7))

## [0.19.1](https://github.com/Mnemorium/mnemorium/compare/v0.19.0...v0.19.1) (2026-10-16)

### Bug Fixes

* **persistence:** install the genre upper-id update trigger ([#280](https://github.com/Mnemorium/mnemorium/issues/280)) ([cee6aa3](https://github.com/Mnemorium/mnemorium/commit/cee6aa36dd137350f8dd13c9178fd5d21f1ba6b8))

## [0.19.0](https://github.com/Mnemorium/mnemorium/compare/v0.18.0...v0.19.0) (2026-10-16)

### Features

* **application:** add the Remove a Gallery use case ([#279](https://github.com/Mnemorium/mnemorium/issues/279)) ([58e1764](https://github.com/Mnemorium/mnemorium/commit/58e17644e575a0b6601c7a5ac481157abacd2957))

## [0.18.0](https://github.com/Mnemorium/mnemorium/compare/v0.17.1...v0.18.0) (2026-10-16)

### Features

* **application:** add the Remove an Image or Video from a Gallery use case ([#276](https://github.com/Mnemorium/mnemorium/issues/276)) ([4921e21](https://github.com/Mnemorium/mnemorium/commit/4921e2183733e3a2a8e812692281402dbaf6fc9c))

## [0.17.1](https://github.com/Mnemorium/mnemorium/compare/v0.17.0...v0.17.1) (2026-10-15)

### Bug Fixes

* complete the security-event catalog and redaction gaps ([#268](https://github.com/Mnemorium/mnemorium/issues/268)) ([#271](https://github.com/Mnemorium/mnemorium/issues/271)) ([a38bb15](https://github.com/Mnemorium/mnemorium/commit/a38bb1547e00c7677dda644032d08fac4a6d4ed7))

## [0.17.0](https://github.com/Mnemorium/mnemorium/compare/v0.16.0...v0.17.0) (2026-10-09)

### Features

* **application:** add the Add an Image or Video to a Gallery use case ([#258](https://github.com/Mnemorium/mnemorium/issues/258)) ([2f17eb5](https://github.com/Mnemorium/mnemorium/commit/2f17eb56ee9f43a3396b4861bb56bc7fd4ff7c79))

## [0.16.0](https://github.com/Mnemorium/mnemorium/compare/v0.15.0...v0.16.0) (2026-10-09)

### Features

* **application:** add the Browse Galleries use case ([#255](https://github.com/Mnemorium/mnemorium/issues/255)) ([2da0269](https://github.com/Mnemorium/mnemorium/commit/2da02696986bc20eb79032e72fbe5931199c6719))

## [0.15.0](https://github.com/Mnemorium/mnemorium/compare/v0.14.1...v0.15.0) (2026-10-09)

### Features

* **application:** add the Create a Gallery use case ([#252](https://github.com/Mnemorium/mnemorium/issues/252)) ([79fa01c](https://github.com/Mnemorium/mnemorium/commit/79fa01c593dfeb26f5569899143ffd91c3db73b4))

## [0.14.1](https://github.com/Mnemorium/mnemorium/compare/v0.14.0...v0.14.1) (2026-10-09)

### Bug Fixes

* **api:** log OBS-002 request-limit 413 rejections ([#251](https://github.com/Mnemorium/mnemorium/issues/251)) ([eea8e64](https://github.com/Mnemorium/mnemorium/commit/eea8e64149af2b6375001a72773c7d89d94c0d3c))

## [0.14.0](https://github.com/Mnemorium/mnemorium/compare/v0.13.1...v0.14.0) (2026-10-08)

### Features

* **application:** register uploaded media via ffprobe ([#243](https://github.com/Mnemorium/mnemorium/issues/243)) ([29af0da](https://github.com/Mnemorium/mnemorium/commit/29af0da7672c569f4a42133be130d2fe47d7bd5b))

## [0.13.1](https://github.com/Mnemorium/mnemorium/compare/v0.13.0...v0.13.1) (2026-10-08)

### Bug Fixes

* **api:** stop echoing framework rejection text in the error envelope ([#237](https://github.com/Mnemorium/mnemorium/issues/237)) ([fb98df5](https://github.com/Mnemorium/mnemorium/commit/fb98df5a18b7a4dd5f6fcc848165bd0af55d3a4b))

## [0.13.0](https://github.com/Mnemorium/mnemorium/compare/v0.12.2...v0.13.0) (2026-10-08)

### Features

* **api:** expose the Library gallery endpoints ([#233](https://github.com/Mnemorium/mnemorium/issues/233)) ([3c52868](https://github.com/Mnemorium/mnemorium/commit/3c52868e598c5249cc39c3d0ba43085c98546798))

## [0.12.2](https://github.com/Mnemorium/mnemorium/compare/v0.12.1...v0.12.2) (2026-10-08)

### Bug Fixes

* **infrastructure:** classify OBS-003 log sites and drop raw error logs ([#229](https://github.com/Mnemorium/mnemorium/issues/229)) ([2bf6a58](https://github.com/Mnemorium/mnemorium/commit/2bf6a587d961f99338d148ccf384e1db2e36ec19))

## [0.12.1](https://github.com/Mnemorium/mnemorium/compare/v0.12.0...v0.12.1) (2026-10-08)

### Bug Fixes

* **domain:** redact secrets in the Debug of Jwt, Security, and Credential ([#219](https://github.com/Mnemorium/mnemorium/issues/219)) ([b65472f](https://github.com/Mnemorium/mnemorium/commit/b65472fd9724d7c0b422441900e79143eaf21dc5))

## [0.12.0](https://github.com/Mnemorium/mnemorium/compare/v0.11.0...v0.12.0) (2026-10-07)

### Features

* **infrastructure:** add Library gallery adapters ([#215](https://github.com/Mnemorium/mnemorium/issues/215)) ([a4e5359](https://github.com/Mnemorium/mnemorium/commit/a4e5359698de73c660155adf40fbeef7fde0a8e7))

## [0.11.0](https://github.com/Mnemorium/mnemorium/compare/v0.10.0...v0.11.0) (2026-10-07)

### Features

* **application:** add Library gallery use cases ([#214](https://github.com/Mnemorium/mnemorium/issues/214)) ([201892d](https://github.com/Mnemorium/mnemorium/commit/201892d0348dbfdf1720a84a7f606d6e8961faba))

## [0.10.0](https://github.com/Mnemorium/mnemorium/compare/v0.9.0...v0.10.0) (2026-10-07)

### Features

* **domain:** add Library gallery models and ports ([#213](https://github.com/Mnemorium/mnemorium/issues/213)) ([934b7c7](https://github.com/Mnemorium/mnemorium/commit/934b7c7d2b8b96cec26e3907b5b7bdf3d2045be1))

## [0.9.0](https://github.com/Mnemorium/mnemorium/compare/v0.8.1...v0.9.0) (2026-10-06)

### Features

* **persistence:** add the Library gallery store ([#210](https://github.com/Mnemorium/mnemorium/issues/210)) ([2957405](https://github.com/Mnemorium/mnemorium/commit/2957405909296c93fa6f34099d1a445414204f54))

## [0.8.1](https://github.com/Mnemorium/mnemorium/compare/v0.8.0...v0.8.1) (2026-10-06)

### Bug Fixes

* **persistence:** log expected constraint rejections at warn ([#206](https://github.com/Mnemorium/mnemorium/issues/206)) ([4c29dfc](https://github.com/Mnemorium/mnemorium/commit/4c29dfccf6e61cf4c3e1288cffdd695fd29acb02))

## [0.8.0](https://github.com/Mnemorium/mnemorium/compare/v0.7.0...v0.8.0) (2026-10-06)

### Features

* emit the security-event catalog from the application layer ([#184](https://github.com/Mnemorium/mnemorium/issues/184)) ([2c30b2d](https://github.com/Mnemorium/mnemorium/commit/2c30b2dbac6674bc451362f3187b523cdf55d414))

## [0.7.0](https://github.com/Mnemorium/mnemorium/compare/v0.6.9...v0.7.0) (2026-10-06)

### Features

* **application:** rate limit the identity login endpoint per client ([#159](https://github.com/Mnemorium/mnemorium/issues/159)) ([5efa76d](https://github.com/Mnemorium/mnemorium/commit/5efa76d313e50c838bd4726b48c9639829a30170))

## [0.6.9](https://github.com/Mnemorium/mnemorium/compare/v0.6.8...v0.6.9) (2026-10-05)

### Bug Fixes

* **api:** log request tracing at debug per OBS-005 ([#195](https://github.com/Mnemorium/mnemorium/issues/195)) ([aecfd98](https://github.com/Mnemorium/mnemorium/commit/aecfd982ad80ebd37b7a36b15e65380630de4dde))

## [0.6.8](https://github.com/Mnemorium/mnemorium/compare/v0.6.7...v0.6.8) (2026-10-05)

### Bug Fixes

* **api:** log limit-exceeded body rejections ([#204](https://github.com/Mnemorium/mnemorium/issues/204)) ([03bb8d4](https://github.com/Mnemorium/mnemorium/commit/03bb8d4eeabc931adc8ff676e119a19de4348948))

## [0.6.7](https://github.com/Mnemorium/mnemorium/compare/v0.6.6...v0.6.7) (2026-10-05)

### Bug Fixes

* **api:** drop the query string from error self links ([#198](https://github.com/Mnemorium/mnemorium/issues/198)) ([d5cda32](https://github.com/Mnemorium/mnemorium/commit/d5cda32945195062f14a0f8e1e7e15420f1016ec))

## [0.6.6](https://github.com/Mnemorium/mnemorium/compare/v0.6.5...v0.6.6) (2026-10-04)

### Bug Fixes

* **domain:** declare asset upload port traits send and sync ([#155](https://github.com/Mnemorium/mnemorium/issues/155)) ([9d993f1](https://github.com/Mnemorium/mnemorium/commit/9d993f195a5058153e0fd6c81cb1365cb78e93f1))

## [0.6.5](https://github.com/Mnemorium/mnemorium/compare/v0.6.4...v0.6.5) (2026-10-04)

### Bug Fixes

* **persistence:** drop the genre upper-id trigger by its real name ([#145](https://github.com/Mnemorium/mnemorium/issues/145)) ([f44232c](https://github.com/Mnemorium/mnemorium/commit/f44232c79b2146b94e4b129f148906a503d5bdf6))

## [0.6.4](https://github.com/Mnemorium/mnemorium/compare/v0.6.3...v0.6.4) (2026-10-04)

### Bug Fixes

* **api:** return 422 for validation failures and document the status taxonomy ([#132](https://github.com/Mnemorium/mnemorium/issues/132)) ([93b8e80](https://github.com/Mnemorium/mnemorium/commit/93b8e80a8685a777edf2eb9c8d261e42d8649f34))

## [0.6.3](https://github.com/Mnemorium/mnemorium/compare/v0.6.2...v0.6.3) (2026-10-03)

### Bug Fixes

* **api:** prevent username enumeration on login ([#138](https://github.com/Mnemorium/mnemorium/issues/138)) ([67ba916](https://github.com/Mnemorium/mnemorium/commit/67ba916ead78fd2a37d20869720ef6be55b3c5ea))

## [0.6.2](https://github.com/Mnemorium/mnemorium/compare/v0.6.1...v0.6.2) (2026-10-03)

### Bug Fixes

* **api:** log only classified request and auth rejections ([#134](https://github.com/Mnemorium/mnemorium/issues/134)) ([56168a0](https://github.com/Mnemorium/mnemorium/commit/56168a085230f191628a7c3d4a0c50984bd1cc9e))

## [0.6.1](https://github.com/Mnemorium/mnemorium/compare/v0.6.0...v0.6.1) (2026-10-03)

### Bug Fixes

* **api:** sanitize JSON extractor rejections and map 415/422 ([#127](https://github.com/Mnemorium/mnemorium/issues/127)) ([3600972](https://github.com/Mnemorium/mnemorium/commit/36009726c0d66e6ae45ba39f0cdd3532f702a6e7))

## [0.6.0](https://github.com/Mnemorium/mnemorium/compare/v0.5.2...v0.6.0) (2026-10-03)

### Features

* **api:** implement the list users endpoint ([#108](https://github.com/Mnemorium/mnemorium/issues/108)) ([1af11a5](https://github.com/Mnemorium/mnemorium/commit/1af11a56e953a3ac368fd7b33d1afc50c1ccf682))

### Bug Fixes

* **infrastructure:** model a missing file as a value, not a port error ([#109](https://github.com/Mnemorium/mnemorium/issues/109)) ([45e5780](https://github.com/Mnemorium/mnemorium/commit/45e57807bc6ce4ab604588391c6427e68d1bad0a))

## [0.5.2](https://github.com/Mnemorium/mnemorium/compare/v0.5.1...v0.5.2) (2026-10-03)

### Bug Fixes

* **api:** add self links to user resource representations ([#69](https://github.com/Mnemorium/mnemorium/issues/69)) ([1110840](https://github.com/Mnemorium/mnemorium/commit/111084003954d5824b160a40d838d7e2eeafaaca))
* **infrastructure:** fail startup on invalid persistence settings ([#102](https://github.com/Mnemorium/mnemorium/issues/102)) ([d89c449](https://github.com/Mnemorium/mnemorium/commit/d89c449f4305d79939534b8e08f4569f78815947))

## [0.5.1](https://github.com/Mnemorium/mnemorium/compare/v0.5.0...v0.5.1) (2026-10-03)

### Bug Fixes

* **domain:** validate configuration deserialization ([#103](https://github.com/Mnemorium/mnemorium/issues/103)) ([9b8392b](https://github.com/Mnemorium/mnemorium/commit/9b8392bd85620b40b56f421379771e7e3ec2da54))

## [0.5.0](https://github.com/Mnemorium/mnemorium/compare/v0.4.1...v0.5.0) (2026-10-03)

### Features

* **agent:** add investigate command ([0404d85](https://github.com/Mnemorium/mnemorium/commit/0404d859b064f7c591eefecaf8d33ec2158f1989))

## [0.4.1](https://github.com/Mnemorium/mnemorium/compare/v0.4.0...v0.4.1) (2026-10-02)

### Bug Fixes

* **persistence:** map SQLite trigger aborts to RepositoryError::Conflict ([#89](https://github.com/Mnemorium/mnemorium/issues/89)) ([5e3911a](https://github.com/Mnemorium/mnemorium/commit/5e3911a7a7b322f7c264b3762734b9391576392e))

## [0.4.0](https://github.com/Mnemorium/mnemorium/compare/v0.3.1...v0.4.0) (2026-10-02)

### Features

* **api:** chunked upload ([#31](https://github.com/Mnemorium/mnemorium/issues/31)) ([a56e441](https://github.com/Mnemorium/mnemorium/commit/a56e4411b9a4a2ee678cbda1a3efb073db04371b))

## [0.3.1](https://github.com/Mnemorium/mnemorium/compare/v0.3.0...v0.3.1) (2026-10-01)

### Bug Fixes

* **api:** declare explicit security for public endpoints ([#48](https://github.com/Mnemorium/mnemorium/issues/48)) ([65e9e5a](https://github.com/Mnemorium/mnemorium/commit/65e9e5aa2b51e424f156f53c382322a6a48c7c41))

## [0.3.0](https://github.com/Mnemorium/mnemorium/compare/v0.2.0...v0.3.0) (2026-09-29)

### Features

* **agent:** add system-architect subagent ([32340d7](https://github.com/Mnemorium/mnemorium/commit/32340d7f94fc63cc0c749865acb7e3b018f362da))

### Bug Fixes

* **agent:** parse system-architect frontmatter ([81e1b85](https://github.com/Mnemorium/mnemorium/commit/81e1b856888d5e1f91fe80d085e2d54a777365f9))

## [0.2.0](https://github.com/Mnemorium/mnemorium/compare/v0.1.8...v0.2.0) (2026-09-26)

### Features

* **application:** add configurable logging settings ([#21](https://github.com/Mnemorium/mnemorium/issues/21)) ([d30aa45](https://github.com/Mnemorium/mnemorium/commit/d30aa45b29fa866ae9ae35c6008f7666cd8a8d5a))

## [0.1.8](https://github.com/Mnemorium/mnemorium/compare/v0.1.7...v0.1.8) (2026-09-25)

### Bug Fixes

* **application:** fix the error handling in token-provider ([#17](https://github.com/Mnemorium/mnemorium/issues/17)) ([1c0ed0d](https://github.com/Mnemorium/mnemorium/commit/1c0ed0de142f8848790db618a0d1caf83c014c31))

## [0.1.7](https://github.com/Mnemorium/mnemorium/compare/v0.1.6...v0.1.7) (2026-09-13)

### Bug Fixes

* **api:** change media to mime ([#7](https://github.com/Mnemorium/mnemorium/issues/7)) ([dd723b0](https://github.com/Mnemorium/mnemorium/commit/dd723b088c5d50e49007960a9d3cf1241f38d929))
* **api:** remove media ([#8](https://github.com/Mnemorium/mnemorium/issues/8)) ([70b4c85](https://github.com/Mnemorium/mnemorium/commit/70b4c8527c8e495cd810becdae4faa4db5d28807))
