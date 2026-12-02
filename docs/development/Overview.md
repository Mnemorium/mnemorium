# Overview

## Architecture rules

The architecture invariants — layer direction, bounded-context ownership, cross-context orchestration and cascade scope
— are normative in `docs/development/TechnicalDesign.md` § 2 (Architecture), where their `ARCH-*` rules live. This
document describes the source layout those rules constrain.

## Source code structure

```text
└── src
    ├── bin
    │   ├── openapi.rs
    │   └── server.rs
    └── lib
        ├── application
        │   ├── port
        │   └── use_case
        ├── domain
        │   ├── alias.rs
        │   ├── model
        │   ├── port
        │   │   └── error.rs
        │   └── service
        └── infrastructure
            ├── inbound
            │   ├── media_ingest.rs
            │   ├── rest.rs
            │   └── rest
            │       ├── api_error.rs
            │       ├── app_state.rs
            │       ├── hal.rs
            │       ├── handler.rs
            │       ├── handler
            │       │   ├── asset
            │       │   ├── asset.rs
            │       │   ├── get_health.rs
            │       │   ├── identity
            │       │   ├── identity.rs
            │       │   ├── library
            │       │   ├── library.rs
            │       │   ├── user
            │       │   └── user.rs
            │       ├── middleware.rs
            │       └── middleware
            │           ├── auth.rs
            │           ├── hal_errors.rs
            │           ├── rate_limit.rs
            │           └── trace.rs
            ├── logging.rs
            ├── outbound
            │   ├── argon2
            │   ├── file_system
            │   ├── infer
            │   ├── jwt
            │   ├── media_probe.rs
            │   ├── notify
            │   ├── random
            │   ├── sha2
            │   └── sqlx
            │       └── model
            └── use_case_factory
```

| Entity                                                                                | Description                                                                                                                                                              |
| ------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `docs`                                                                                |                                                                                                                                                                          |
| `src`                                                                                 |                                                                                                                                                                          |
| `src/bin`                                                                             |                                                                                                                                                                          |
| `src/bin/openapi.rs`                                                                  | Contract generator; writes the `OpenAPI` document the `api-docs` feature serves to standard output                                                                       |
| `src/bin/server.rs`                                                                   | Server entrypoint; launches the composition root in `src/lib/app.rs`                                                                                                     |
| `src/lib`                                                                             |                                                                                                                                                                          |
| `src/lib/app.rs`                                                                      | Composition root: startup order, graceful shutdown and the process-lifetime adapters (`STY-RUST-064`)                                                                    |
| `src/lib/application`                                                                 | App Layer                                                                                                                                                                |
| `src/lib/application/field_update.rs`                                                 | Tri-state field a partial-update command leaves alone, clears or replaces                                                                                                |
| `src/lib/application/port`                                                            | Application use-case interfaces (one application use case per file); the root is the import surface for them                                                             |
| `src/lib/application/port/identify_music.rs`                                          | Internal identify-music use-case port, with no HTTP surface                                                                                                              |
| `src/lib/application/port/identify_video.rs`                                          | Identify-video use-case port: kind-scoped name search guarded by `view_metadata`                                                                                         |
| `src/lib/application/port/resolve_video_metadata.rs`                                  | Resolve-video-metadata use-case port: routed reference resolution guarded by `view_metadata`                                                                             |
| `src/lib/application/port/create_movie.rs`                                            | Create-film use-case port: upsert by video, guarded by `create_child`                                                                                                    |
| `src/lib/application/authorization.rs`                                                | Application authorizer: loads the resource chain, grants and relations, calls the domain engine, emits `authz_failed` and decides concealment                            |
| `src/lib/application/port/update_movie.rs`                                            | Patch-film use-case port: absent-keeps/null-clears over a film's metadata                                                                                                |
| `src/lib/application/port/create_series.rs`                                           | Create-show use-case port: insert-only show creation                                                                                                                     |
| `src/lib/application/port/update_series.rs`                                           | Patch-show use-case port: show metadata only, seasons untouched                                                                                                          |
| `src/lib/application/port/put_series_season.rs`                                       | Put-season use-case port: create or replace a season by index                                                                                                            |
| `src/lib/application/port/update_series_season.rs`                                    | Patch-season use-case port: name and cover only                                                                                                                          |
| `src/lib/application/port/put_series_episode.rs`                                      | Put-episode use-case port: create or replace an episode and its video by index                                                                                           |
| `src/lib/application/port/update_series_episode.rs`                                   | Patch-episode use-case port: metadata only, video untouched                                                                                                              |
| `src/lib/application/use_case`                                                        | Application use-case implementations (one per file); the root is the import surface for them                                                                             |
| `src/lib/application/use_case/identify_music.rs`                                      | Identify-music use case: reports unavailable with no configured provider, distinct from a search that found no candidate                                                 |
| `src/lib/application/use_case/identify_video.rs`                                      | Identify-video use case: filters the interpreted queries by kind before the first-hit search                                                                             |
| `src/lib/application/use_case/resolve_video_metadata.rs`                              | Resolve-video-metadata use case: rejects a response of another kind or another episode position                                                                          |
| `src/lib/application/use_case/create_movie.rs`                                        | Create-film use case: upsert by video, cross-kind check and genre replacement                                                                                            |
| `src/lib/application/use_case/update_movie.rs`                                        | Patch-film use case: read/manage decision, metadata only                                                                                                                 |
| `src/lib/application/use_case/create_series.rs`                                       | Create-show use case: insert-only, no seasons                                                                                                                            |
| `src/lib/application/use_case/update_series.rs`                                       | Patch-show use case: metadata only, seasons and episodes untouched                                                                                                       |
| `src/lib/application/use_case/put_series_season.rs`                                   | Put-season use case: creates or replaces a season, keeping its episodes                                                                                                  |
| `src/lib/application/use_case/update_series_season.rs`                                | Patch-season use case: name and cover only                                                                                                                               |
| `src/lib/application/use_case/put_series_episode.rs`                                  | Put-episode use case: creates or replaces an episode and its video                                                                                                       |
| `src/lib/application/use_case/update_series_episode.rs`                               | Patch-episode use case: metadata only, video untouched                                                                                                                   |
| `src/lib/domain`                                                                      | Domain Layer                                                                                                                                                             |
| `src/lib/domain/alias.rs`                                                             | Type alias for the project (ex: which integer to use for IDs)                                                                                                            |
| `src/lib/domain/model`                                                                | Aggregate, Entity, Value object declaration; the root is the import surface for them                                                                                     |
| `src/lib/domain/model/artwork.rs`                                                     | Downloaded artwork carried as image content plus its sniffed media type                                                                                                  |
| `src/lib/domain/model/genre.rs`                                                       | Shared genre vocabulary mapping every provider's spelling onto one canonical value                                                                                       |
| `src/lib/domain/model/external_ref.rs`                                                | Provider-tagged reference to one item a metadata provider issued                                                                                                         |
| `src/lib/domain/model/media_metadata.rs`                                              | Provider-independent film, show and episode metadata, referring to artwork as image content                                                                              |
| `src/lib/domain/model/video_candidate.rs`                                             | Video search candidate and the film, show or episode lookup target                                                                                                       |
| `src/lib/domain/model/media_query.rs`                                                 | Search query a media name yields, its media kind and episode position                                                                                                    |
| `src/lib/domain/model/music_candidate.rs`                                             | Provider-independent album, release and recording candidate, plus the resolution target                                                                                  |
| `src/lib/domain/model/music_metadata.rs`                                              | Provider-independent album, release and recording metadata, with editions, mediums and artist credits                                                                    |
| `src/lib/domain/model/music_query.rs`                                                 | Music query for an album, a release or a recording, with its artist and year evidence                                                                                    |
| `src/lib/domain/model/action.rs`                                                      | Action catalog and the read/administration classification                                                                                                                |
| `src/lib/domain/model/grant.rs`                                                       | Grant: principal, role, child kind and effect                                                                                                                            |
| `src/lib/domain/model/resource.rs`                                                    | Resource, resource kind, visibility and the authorization-parent chain                                                                                                   |
| `src/lib/domain/port`                                                                 | Port interface declaration; the root is the import surface for them                                                                                                      |
| `src/lib/domain/port/error.rs`                                                        | Outbound port errors: the shared Repository and External Service families, plus each port's own error family                                                             |
| `src/lib/domain/port/music_metadata_provider.rs`                                      | Outbound port asking an external metadata provider to search music and to resolve one album, release or recording                                                        |
| `src/lib/domain/port/resource_repository.rs`                                          | Port reading resources with their chain and relations, and reassigning an asset's holder                                                                                 |
| `src/lib/domain/port/grant_repository.rs`                                             | Port persisting and querying grants                                                                                                                                      |
| `src/lib/domain/port/video_metadata_provider.rs`                                      | Outbound port asking an external metadata provider to search and to resolve one film, show or episode                                                                    |
| `src/lib/domain/service`                                                              | Domain Service implementation; the root is the import surface for them, and see Terms Glossary for more info on the term                                                 |
| `src/lib/domain/service/authorization_engine.rs`                                      | Pure authorization engine deciding one action over a resource's stored chain and grants                                                                                  |
| `src/lib/domain/service/media_name_interpreter.rs`                                    | Media-name interpreter turning a file or folder name into ordered, evidence-backed search queries                                                                        |
| `src/lib/domain/service/country_code.rs`                                              | ISO 3166-1 alpha-2 country-code shape and uppercase normalization                                                                                                        |
| `src/lib/domain/service/release_order.rs`                                             | Stable compact-disc partition and edition tie-breaks over album editions and release candidates                                                                          |
| `src/lib/infrastructure/inbound/media_ingest.rs`                                      | Runtime driving the startup ingest scan and the filesystem change observer, drained on shutdown                                                                          |
| `src/lib/infrastructure/inbound/rest`                                                 | HTTP adapter layer; the root is the import surface for its modules                                                                                                       |
| `src/lib/infrastructure/inbound/rest/api_error.rs`                                    | API Error declaration                                                                                                                                                    |
| `src/lib/infrastructure/inbound/rest/app_state.rs`                                    | Application state shared by the HTTP layer: immutable configuration, instance identity and per-context use-case factories                                                |
| `src/lib/infrastructure/inbound/rest/hal.rs`                                          | Shared HAL types and helpers: link types, the `application/hal+json` media type, and the `hal_json` wrapper                                                              |
| `src/lib/infrastructure/inbound/rest.rs`                                              | REST module root: declares the submodules and builds the OpenAPI document (`openapi`)                                                                                    |
| `src/lib/infrastructure/inbound/rest/handler.rs`                                      | Declares the route table (`setup_routes`), serves the public API index, registers each context's routes and installs the `tracing` and `hal_errors` middleware           |
| `src/lib/infrastructure/inbound/rest/handler`                                         | Endpoint-only HTTP handlers, one folder per bounded context; shared payloads, links and helpers live in the context module file; the root is the import surface for them |
| `src/lib/infrastructure/inbound/rest/handler/library/get_movie_identify.rs`           | Film identification reads over the configured video provider                                                                                                             |
| `src/lib/infrastructure/inbound/rest/handler/library/get_series_identify.rs`          | Show identification reads over the configured video provider                                                                                                             |
| `src/lib/infrastructure/inbound/rest/handler/library/get_movie_identify_metadata.rs`  | Film reference resolution over the configured video provider                                                                                                             |
| `src/lib/infrastructure/inbound/rest/handler/library/get_series_identify_metadata.rs` | Show and episode reference resolution over the configured video provider                                                                                                 |
| `src/lib/infrastructure/inbound/rest/handler/library/get_music_identify.rs`           | Music identification reads over the configured music provider                                                                                                            |
| `src/lib/infrastructure/inbound/rest/handler/library/get_music_identify_metadata.rs`  | Album, release and recording reference resolution over the configured music provider                                                                                     |
| `src/lib/infrastructure/inbound/rest/handler/library/post_movie.rs`                   | Create a film from a video (upsert by video)                                                                                                                             |
| `src/lib/infrastructure/inbound/rest/handler/library/post_movie_apply.rs`             | Apply external metadata to a film                                                                                                                                        |
| `src/lib/infrastructure/inbound/rest/handler/library/patch_movie.rs`                  | Patch one film's metadata                                                                                                                                                |
| `src/lib/infrastructure/inbound/rest/handler/library/post_series.rs`                  | Create a show                                                                                                                                                            |
| `src/lib/infrastructure/inbound/rest/handler/library/patch_series.rs`                 | Patch one show's metadata                                                                                                                                                |
| `src/lib/infrastructure/inbound/rest/handler/library/put_series_season.rs`            | Create or replace a season by index                                                                                                                                      |
| `src/lib/infrastructure/inbound/rest/handler/library/patch_series_season.rs`          | Patch one season's name or cover                                                                                                                                         |
| `src/lib/infrastructure/inbound/rest/handler/library/put_series_episode.rs`           | Create or replace an episode by index                                                                                                                                    |
| `src/lib/infrastructure/inbound/rest/handler/library/patch_series_episode.rs`         | Patch one episode's metadata                                                                                                                                             |
| `src/lib/infrastructure/inbound/rest/middleware`                                      | Axum middleware (authentication, rate limiting, tracing, HAL error envelope)                                                                                             |
| `src/lib/infrastructure/outbound`                                                     | Outbound Port adapter declaration                                                                                                                                        |
| `src/lib/infrastructure/outbound/argon2`                                              | Argon2 password hasher adapter                                                                                                                                           |
| `src/lib/infrastructure/outbound/envy`                                                | Environment adapters: the configuration loader and the state creation seeds, both mapping the prefixed variables onto their model                                        |
| `src/lib/infrastructure/outbound/file_system`                                         | Configuration source, file storage, instance state and read-only media-source adapters                                                                                   |
| `src/lib/infrastructure/outbound/file_system/media_source.rs`                         | Read-only media-source adapter walking the library root, skipping hidden entries and symbolic links                                                                      |
| `src/lib/infrastructure/outbound/jwt`                                                 | JWT token provider adapter                                                                                                                                               |
| `src/lib/infrastructure/outbound/media_probe.rs`                                      | Media probe adapter decoding images in-process and videos through `ffprobe`                                                                                              |
| `src/lib/infrastructure/outbound/infer`                                               | Content-type sniffer adapter over `infer`, reporting a file's media type and nothing else                                                                                |
| `src/lib/infrastructure/outbound/notify/media_change_source.rs`                       | Change-source adapter observing the library root with `notify` and translating create, rename and remove events                                                          |
| `src/lib/infrastructure/outbound/random`                                              | Password and secret generator adapters                                                                                                                                   |
| `src/lib/infrastructure/outbound/reqwest`                                             | External metadata adapters over `reqwest`, with the shared failure classification and the bounded artwork client                                                         |
| `src/lib/infrastructure/outbound/reqwest/musicbrainz.rs`                              | `MusicBrainz` adapter: query escaping, request pacing and bounded retry, mapping, and Cover Art Archive artwork                                                          |
| `src/lib/infrastructure/outbound/reqwest/tmdb.rs`                                     | TMDB adapter: search and detail mapping, bearer or query-key authentication                                                                                              |
| `src/lib/infrastructure/outbound/reqwest/omdb.rs`                                     | `OMDb` adapter: search and detail mapping, `Response:"False"` and invalid-key handling                                                                                   |
| `src/lib/infrastructure/outbound/sha2`                                                | SHA-256 content hasher adapter                                                                                                                                           |
| `src/lib/infrastructure/outbound/sqlx`                                                | SQLx/SQLite repository adapters, the pool initialiser and migrations, and the fixtures their tests share; the root is the import surface for them                        |
| `src/lib/infrastructure/outbound/sqlx/model`                                          | SQLx row models; the root is the import surface for them                                                                                                                 |
| `src/lib/infrastructure/outbound/sqlx/resource_repository.rs`                         | Resource adapter reading the authorization-parent chain and relations, and reassigning an asset's holder                                                                 |
| `src/lib/infrastructure/outbound/sqlx/grant_repository.rs`                            | Grant adapter persisting and querying grants                                                                                                                             |
| `src/lib/infrastructure/seed.rs`                                                      | Test-only seed data applied behind the `test-seed` feature                                                                                                               |
| `src/lib/infrastructure/use_case_factory`                                             | Per-context factories building use cases on demand                                                                                                                       |
| `src/lib/infrastructure/logging.rs`                                                   | `tracing` subscriber implementing the `logging` capability: the rotating file sink, the standard-output sink and the security floor (`REQ-LOGGING-001`–`004`)            |

Every module root (`x.rs` beside `x/`) is the import surface for its children: callers import
`crate::…::<root>::<Item>`, and the root re-exports exactly what they use (`STY-RUST-086`,
[TechnicalDesign.md](TechnicalDesign.md) § 6.7).

An **application use case** (`port/<name>.rs` plus `use_case/<name>.rs`) is a technical unit. A **business use case** in
[UseCases.md](UseCases.md) is business-level and may be implemented by several application use cases.

## Startup

`src/lib/app.rs` is the composition root and runs the startup in a fixed order:

1. Establish or load the instance state (`state.yaml`; `TechnicalDesign.md` § 10.2). `LoadState` reads the datastore's
   presence through its `DatastorePresence` port first, so a datastore without state fails instead of regenerating the
   secrets, and it reads the `MNEMORIUM_PEPPER` / `MNEMORIUM_JWT_SECRET` creation seeds through its seed port. A
   restored state with a wider mode is tightened to `0600` before it is read.
2. Resolve the configuration (built-in defaults → `config.yaml` → environment), writing the default configuration file
   when it is absent and logging the settings the environment overrode.
3. Install the logging subscriber and emit the first-boot lifecycle events.
4. Initialize the Root Admin, open the SQLite datastore at `mnemorium.db`, create the storage directories, and build
   `AppState` with the immutable configuration, the immutable state and the per-context factories.

With the `test-seed` feature the composition root also applies the seed data after the Root Admin and before the storage
check: it creates the library root when absent, materialises the demo media under it, creates the demo accounts and file
rows, and runs the scripts through a second `sqlx` migrator. A normal start still never creates the operator's mount.

The Library factory resolves the video metadata chain from the immutable configuration when its `identify_video()` or
`resolve_video_metadata()` accessor is called: the configured links are built in index order, and an empty provider list
leaves identification unavailable, so the internal `IdentifyVideo` use case reports "unavailable" rather than "no
match". Configuring a provider sends no request until a trigger identifies a video.

## Server lifecycle

The composition root (`src/lib/app.rs`, launched by the binary `src/bin/server.rs`) shuts down gracefully on `SIGINT`
and `SIGTERM`:

1. The signal stops the listener: new connections are refused.
2. In-flight requests drain to completion; idle keep-alive connections are closed.
3. `axum::serve` returns and the process exits with code `0`.

Because the `/health` endpoint starts failing as soon as the drain begins, orchestrators stop routing traffic to the
instance while existing requests finish.

The supervisor controls the hard termination window:

- **Docker**: `docker stop` sends `SIGTERM`, then `SIGKILL` after the grace period (default 10 s). A media completion
  (`POST /api/v1/asset/upload/{id}/complete` for a `video/*` upload) runs an `ffprobe` probe for up to 30 s plus a 5 s
  admission wait, so the default grace truncates an in-flight completion; raise the grace
  (`docker stop --time <seconds>`, or `stop_grace_period` in compose) above the probe bound, for example
  `stop_grace_period: 60s`.
- **systemd**: `KillSignal=SIGTERM` is the default; size `TimeoutStopSec` to the longest expected drain plus a margin
  for filesystem syncs (`TimeoutStopSec=120` is a safe starting point on networked storage).
- **launchd**: use `launchctl bootout` (sends `SIGTERM` and waits); avoid `launchctl kickstart -k`, which sends
  `SIGKILL` and truncates in-flight I/O.

## Domain model

```puml
@startuml

hide empty members
skinparam style strictuml



class MusicRecording {
  name: string
  isrc_code: string
  index: TrackIndex
}

class MusicGroup {
  name: string
}

class MusicAlbum {
  name: string
  production_type: string
  release_date: date
}

class MusicMedium {
  type: string
  index: MediumIndex
}


class MusicPlaylist {
  name: string
  is_public: boolean
  created_at: date
  last_modified_at: date
}

class Movie {
  name: string
  plot: string
  country_of_origin: string
  release_date: date
}

class Series {
  name: string
  plot: string
  country_of_origin: string
  first_air_date: date
}

class Season {
  index: SeasonIndex
  name: string
}

class Episode {
  index: EpisodeIndex
  name: string
  plot: string
  air_date: date
}

class User {
  username: string
  email: string
  role: string
}

class Credential {
  hashSecret: string
  salt: string
}

class Person {
  given_name: string
  family_name: string
  gender: string
  birth_date: string
}

class Genre {
  name: string
}

class Video {
  duration_sec: int
  codec: string
  width: int
  height: int
  frame_count: int
  bitrate_bps: int
  bit_depth: int
  pixel_format: string
  scan_type: string
}

class AudioStream {
  index: int
  name: string
  default_track: bool
  commentary: bool
}


class Audio {
  name: string
  duration_sec: int
  codec: string
  channels: string
  channel_layout: string
  sample_rate_hz: float
  bit_depth: int
  bit_rate_bps: float
  block_size: int
}

class SubtitleStream {
  index: int
  name: string
  format: string
  default: bool
}

class Gallery {
  name: string
  created_at: date
  last_modified: date
  is_public: boolean
}

class GalleryItem {
  added_at: date
}

class Image {
  name: string
  width_px: int
  height_px: int
  orientation: string
  created_at: date
}

class Language {
  name: string
  code: string
}


class File {
  path: string
  mime_type: string
  uploaded_at: date
  integrity_hash: string
  is_public: boolean
}

Movie "*" -- "*" Genre: Categorize by >
Movie "1" -- "1" Video: Subject in >

Series "*" -- "*" Genre: Categorize by >
Series "1" -- "*" Season: Contains >
Season "1" -- "*" Episode: Sequences >
Episode "1" -- "1" Video: Subject in >

Person "1" -- "*" Movie: Direct >
Person "*" -- "*" Movie: Acted in >
Person "*" -- "*" MusicGroup: Is part of >


MusicAlbum "1" -- "*" MusicMedium : Packages >
MusicAlbum "*" -- "*" Genre: Categorize by >

MusicMedium "1" -- "*" MusicRecording : Sequences >

MusicPlaylist "*" -- "*" MusicRecording : Sequences >

MusicRecording "*" -- "*" MusicGroup: Made by >

Video "1" -- "*" AudioStream: Embeds >
Video "1" -- "*" SubtitleStream: Embeds >
Video "1" -- "1" File: Stored in >

AudioStream "*" -- "1" Language: Is in >

SubtitleStream "*" -- "*" Language: Is in >

Image "1" -- "*" Movie: Is thumbnail for >
Image "1" -- "1" File: Store in >


User "1" -- "1" Credential: Authenticates with >
User "1" -- "*" MusicPlaylist : Creates >
User "1" -- "*" Gallery: Creates >
User "1" -- "*" File : Manage >

Audio "1" -- "*" AudioStream: Describe >
Audio "1" -- "*" MusicRecording: Describe >
Audio "1" -- "1" File: Store in >

Gallery "1" -- "*" GalleryItem: Collects >
GalleryItem "1" -- "0..1" Image: References >
GalleryItem "1" -- "0..1" Video: References >

note bottom of GalleryItem
  Exactly one of Image or Video is referenced, never both.
end note

@enduml
```

| **Term**           | **Description**                                                                                                                                                                                                                                                                                          |
| ------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Person**         | Fundamental identifying information representing an individual human being (e.g., real name, date of birth).                                                                                                                                                                                             |
| **User**           | An account or actor actively interacting with the application.                                                                                                                                                                                                                                           |
| **Credential**     | An authentication factor (e.g., password hash, API token, OAuth secret) used to verify a User's identity.                                                                                                                                                                                                |
| **MusicGroup**     | An entity representing a musical performer or ensemble, such as a band, orchestra, choir, or solo artist.                                                                                                                                                                                                |
| **MusicPlaylist**  | A user-created, ordered collection of **MusicRecording**.                                                                                                                                                                                                                                                |
| **MusicAlbum**     | A curated, top-level commercial or conceptual collection of **MusicRecording** by an **MusicGroup**.                                                                                                                                                                                                     |
| **MusicMedium**    | The specific physical or digital container that sequences **MusicRecording** occurrences (e.g., a specific CD, cassette tape, vinyl disc side, or digital volume).                                                                                                                                       |
| **MediumIndex**    | The album-scoped identity and type of a **MusicMedium**; a medium is addressed by its index within its album.                                                                                                                                                                                            |
| **TrackIndex**     | The placement of a **MusicRecording** within the container that sequences it: an album-scoped medium index or a zero-based playlist index.                                                                                                                                                               |
| **MusicRecording** | A unique master audio capture or sound recording session, independent of the physical formats on which it is distributed.                                                                                                                                                                                |
| **Movie**          | A self-contained, long-form narrative or documentary film produced for artistic, cinematic, or entertainment purposes.                                                                                                                                                                                   |
| **Series**         | A show whose story is told across ordered seasons of episodes.                                                                                                                                                                                                                                           |
| **Season**         | An ordered group of **Episode** within a **Series**, addressed by its index within that series.                                                                                                                                                                                                          |
| **Episode**        | One instalment of a **Season**, addressed by its index within that season and backed by exactly one **Video**.                                                                                                                                                                                           |
| **SeasonIndex**    | The series-scoped identity of a **Season**; a season is addressed by its index within its series.                                                                                                                                                                                                        |
| **EpisodeIndex**   | The season-scoped identity of an **Episode**; an episode is addressed by its index within its season.                                                                                                                                                                                                    |
| **Video**          | An abstract domain representation of a video file                                                                                                                                                                                                                                                        |
| **SubtitleStream** | A text data stream embedded within a video container that provides timed subtitle or caption text.                                                                                                                                                                                                       |
| **AudioStream**    | A discrete audio track or channel stream embedded within a multi-stream media file.                                                                                                                                                                                                                      |
| **Language**       | A standardized natural human language used for text, speech, or subtitle localization (e.g., ISO 639-1 code).                                                                                                                                                                                            |
| **Genre**          | A categorical classification used to group media assets (e.g., **Movie**, **MusicAlbum**) by shared stylistic, thematic, or musical conventions.                                                                                                                                                         |
| **File**           | A physical computer file stored within a file system or object storage.                                                                                                                                                                                                                                  |
| **Image**          | An abstract domain representation of an image file                                                                                                                                                                                                                                                       |
| **Gallery**        | An aggregated, ordered collection of visual assets, such as **Image** and **Video**. A media item belongs to at most one **Gallery**. Gallery `0` is the system-owned default gallery: public, undeletable, and it holds no media automatically. Deleting an item deletes it permanently from the system |
| **GalleryItem**    | A position-aware entry within a **Gallery** that references exactly one **Image** or **Video**.                                                                                                                                                                                                          |
| **Audio**          | An abstract domain representation of an audio file or a Audio Stream details                                                                                                                                                                                                                             |

## Bounded context

| Name          | Description                                                               |
| ------------- | ------------------------------------------------------------------------- |
| Identity      | Authentication and identity validation                                    |
| User          | Managing user records, profiles, lifecycle, and administrative operations |
| Library       | User's collection of media                                                |
| Configuration | Manage service configuration                                              |
| Asset         | Manage files                                                              |

**Architecture decision (cascade scope):** `ON DELETE CASCADE` is used only within one bounded context (for example
`gallery` → `gallery_item`). A cross-context link — `image`/`video` → `file` — does not cascade: deleting an Asset-owned
`file` row would cascade into Library-owned `image`/`video` rows and thereby violate the Library context's ownership, so
the application orchestrates the deletion instead (`ARCH-004`; `PERS-020` states the persistence form).

## Branch naming and PR title naming

PR titles follow the [Conventional Commits v1.0.0](https://www.conventionalcommits.org/en/v1.0.0/) specification: the
type at the start of the title determines the semantic version bump (see [Versioning](#versioning) below). The allowed
types are enforced by the semantic PR gating job in `.github/workflows/pull-request.yml`
(`amannn/action-semantic-pull-request`).

### Branch naming

Format: `{type}({scope})/{description}`, kebab-case.

Examples:

- `feat(application)/serve-media`
- `fix(devops)/fix-dockerfile`
- `docs(agent)/spellcheck-dead`

### PR title naming

Format: `{type}({scope}): {description}` — enforced by CI.

For intentional breaking changes, add `!` after the type/scope:

- `feat(api)!: rename endpoints`
- `fix(api)!: change response schema`

Examples:

- `feat(application): serve media via streaming`
- `fix(devops): fix Dockerfile registry`
- `perf(application): speed up library scan`

### Docs-only PRs

A PR whose type is `docs` should only change documentation: files under `docs/`, any `*.md` file, `mkdocs.yml`, or image
assets (`*.png` anywhere, or any file under `.github/assets/`). No CI job enforces the file set — it is a review
convention, and a `docs` PR that also changes code or tooling makes its changelog entry and release notes misleading.
Use another type (for example `build` or `chore`) for tooling or dependency updates.

### Type prefixes

| Prefix   | Description                                  | Version bump |
| -------- | -------------------------------------------- | ------------ |
| feat     | New feature                                  | MINOR        |
| fix      | Bug fix (including production fixes)         | PATCH        |
| perf     | Performance improvement                      | PATCH        |
| refactor | Code cleanup/restructure, no behavior change | none         |
| docs     | Documentation changes                        | none         |
| test     | Tests and test improvements                  | none         |
| build    | Build system and dependency changes          | none         |
| ci       | CI/CD workflow changes                       | none         |
| chore    | Maintenance tasks                            | none         |

A `!` after the type/scope (or a `BREAKING CHANGE:` footer) marks a breaking change and bumps MAJOR regardless of type.

## Versioning

The version follows [semantic versioning](https://semver.org/) (`MAJOR.MINOR.PATCH`). It is computed automatically on
merge by [semantic-release](https://semantic-release.org/) from the commits since the last tag, using the
[Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/) preset:

| Bump  | Trigger                                                                |
| ----- | ---------------------------------------------------------------------- |
| MAJOR | A commit with a `!` marker or a `BREAKING CHANGE:` footer              |
| MINOR | At least one `feat` commit (and no breaking change)                    |
| PATCH | At least one `fix` or `perf` commit (and no `feat` or breaking change) |
| none  | `refactor`, `docs`, `test`, `build`, `ci`, and `chore` only            |

When a release is needed, the release workflow (`.github/workflows/cd.yml`) runs semantic-release, which:

1. Bumps the version in `Cargo.toml` and `Cargo.lock`, and regenerates `THIRD_PARTY_NOTICES.txt` from the bumped crate
   graph.
2. Builds the Docker image at the new version.
3. Commits `CHANGELOG.md`, `Cargo.lock`, `THIRD_PARTY_NOTICES.txt`, and `Cargo.toml` as `github-actions[bot]`.
4. Tags the commit (`v<version>`) and pushes it.
5. Publishes the GitHub release (with generated release notes) and pushes the Docker image.

### Release process

The release workflow (`.github/workflows/cd.yml`) runs when a pull request is merged into `main`. Before the merge, the
merge queue validates the queued pull request(s) by running the required checks from the per-area workflows under
`.github/workflows/`, including `docs.yml` and `pull-request.yml`, on the `merge_group` event:

```puml
@startuml
skinparam style strictuml
skinparam activityDiamondBackgroundColor #FFFFFF

|Developer|
start
:Queue the pull request for merging;

|CI|
:Run required checks on merge_group;

|Developer|
:Merge the pull request into main;

|CD|
:Trigger cd.yml on push to main\n(one release at a time);
:Mint a GitHub App token;
:Checkout main with full history;
:Log in to Docker Hub;
:Run semantic-release;

|semantic-release|
:Analyze the commits since the last tag\n(Conventional Commits preset);
if (Is a release needed?) then (yes)
  :Compute the next version\n(MAJOR, MINOR or PATCH);
  :Update CHANGELOG.md;
  :Bump the version in Cargo.toml and Cargo.lock,\nregenerate THIRD_PARTY_NOTICES.txt\nand build the Docker image;
  :Commit the updated files;
  :Create the GitHub release with notes\nand tag the new version;
  :Push the image to wpelletier/mnemorium;

|contract.yml|
:Trigger on the published release;
:Generate openapi.json from the tagged commit\nand verify it reports that version;
:Attach openapi.json to the GitHub release;
:Dispatch backend-contract-released\nto the client repository;

|semantic-release|
else (no)
  :Stop without publishing;
endif
stop
@enduml
```

### Contract release

A published release also publishes the contract a client is built against. The release never depends on it: the release
is complete before this job starts, so a failure there leaves the release untouched and only skips the client
notification.

`.github/workflows/contract.yml` runs on `release: published` — and on `workflow_dispatch` with a `tag` input, so an
older tag can be published again — and does one thing in a fixed order:

1. Checks out the tag, verifies `script/version.sh check <tag>`, and generates the document with
   `cargo run --features api-docs --bin openapi`.
2. Verifies the document reports the tag's version, then digests it.
3. Attaches `openapi.json` to the GitHub release (`gh release upload --clobber`).
4. Dispatches `backend-contract-released` to the client repository named by the `CLIENT_REPOSITORY` variable.

The document is never committed (`REQ-API-014`), and the released image still builds without `api-docs`, so `/doc` and
`/doc/openapi.json` stay absent from it.

The event carries a frozen payload; new fields are additive only, and the client ignores what it does not know:

| Field            | Value                                                     |
| ---------------- | --------------------------------------------------------- |
| `version`        | The release version, without the `v` prefix               |
| `tag`            | The release tag, for example `v0.40.8`                    |
| `backend_sha`    | The commit the tag points at                              |
| `openapi_url`    | `releases/download/<tag>/openapi.json` on this repository |
| `openapi_sha256` | SHA-256 of the attached bytes                             |

The event is dispatched last, so the client can fetch the artifact as soon as it arrives; it must verify
`openapi_sha256`, treat a repeated `version` as idempotent, and keep its listener on its default branch
(`repository_dispatch` fires no workflow otherwise).

A failed dispatch is retried and reported in the run summary; the recovery is to run the workflow again for the same tag
— the upload clobbers and the dispatch repeats, which the client already tolerates. `release: published` only fires when
the release is created by a token other than `GITHUB_TOKEN`, so `cd.yml` must keep minting its App token for
semantic-release.

## GitHub token

The review pipeline reaches GitHub through the `github` MCP server:

- grant `pull-requests: write` to read the pull request diff and post the review comment, and `issues: write` to list
  and file issues;
- set `GITHUB_MCP_TOKEN` in your environment for the MCP server; a personal access token works;
- the MCP server connects on its own; no `gh` CLI is required.

The issue-triage workflow (`.github/workflows/triage.yml`) is separate: it reaches GitHub through the `gh` CLI and never
uses the MCP server. A single job runs with `permissions: contents: read, issues: write`, installs OpenCode from npm
(`@opencode/cli@2.0.22`, on Node `24.19.0` via `actions/setup-node`), and runs an unattended sweep
(`opencode run --standalone`) whose prompt is inline in the workflow. `gh` reads the workflow's own `GITHUB_TOKEN` from
`GH_TOKEN`; there is no GitHub App, no minted token, and no separate apply step. The agent's shell is restricted to
`gh issue` commands (with `gh issue delete` and `gh issue transfer` denied) by the `OPENCODE_CONFIG_CONTENT` permission
set, and issue text is treated as untrusted data.

The sweep runs on a weekly `schedule` and on a manual `workflow_dispatch`. There is no dry-run mode: every run writes to
GitHub.

The workflow requires:

- variable `AGENT_TRIAGE_MODEL` — the model the sweep runs with;
- secret `OPENCODE_API_KEY` — the OpenCode provider credential.

It uses the repository's own `GITHUB_TOKEN` for GitHub; no App secrets or environment approval are needed.
