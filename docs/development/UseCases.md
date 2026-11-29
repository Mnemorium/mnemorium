# Use Cases

Catalog of the **business use cases** of Mnemorium. Each entry describes a capability initiated by an actor; it is a
business-level view, not a one-to-one list of the application's implementation units.

A business use case is implemented by one or more **application use cases** — the `port/<name>.rs` /
`use_case/<name>.rs` pair governed by [TechnicalDesign.md](TechnicalDesign.md) § 9 (Use cases). The catalog does not
list them: an entry describes the capability, not the code that implements it.

The entry format is the contract in [TechnicalDesign.md](TechnicalDesign.md) § 5 (Business use case format), `DOC-005`,
`DOC-007` and `DOC-008`: the fields, the trigger doctrine, the parameters and the diagram conventions all live there. An
entry states intent and outcome in business terms; the validation criteria of a capability belong to its specification,
never to its entry.

The catalog is organised by package, following the [Overview](Overview.md#bounded-context). A bounded context is a
package, and a context that divides into areas lists them as sub-packages. Each package carries its diagram and the
entries it owns, so the section an entry sits in is its package. A capability that spans several packages is filed where
it is owned; [TechnicalDesign.md](TechnicalDesign.md) § 7.3 governs how its writes stay atomic.

The master diagram below is the package view of the whole catalog:

```puml
@startuml
skinparam style strictuml

package "Identity" as Identity {
}
package "User" as User {
}
package "Library" as Library {
  package "Gallery" as Gallery {
  }
  package "Music" as Music {
  }
  package "Video" as Video {
  }
}
package "Configuration" as Configuration {
}
package "Asset" as Asset {
}
@enduml
```

## Identity

```puml
@startuml
left to right direction
skinparam style strictuml

actor "Standard User" as StandardUser
actor "Admin" as Admin

package "Identity" {
  usecase "UC-002 - Authenticate" as UC002
  usecase "UC-003 - Initialize the root admin" as UC003
  usecase "UC-024 - Administer user permissions" as UC024
}

StandardUser --> UC002
Admin --> UC003
Admin --> UC024
@enduml
```

### UC-002 - User Authentication

#### Description

Allow a registered user to securely authenticate with the system using valid credentials and gain access to authorized
features and resources.

#### Primary actor

- Standard User

#### Parameters

- username — the account name the user presents; required.
- password — the secret the user presents; required.

#### Pre condition(s)

- The user is registered: an account with its credential exists in the system.

#### Trigger

- The user submits an authentication request.

#### Happy path

1. The user submits an authentication request.
2. The system finds the user by username.
3. The system verifies the password against the password the account holds.
4. The system issues a token identifying the user.
5. The user gains access to the authorized features and resources.

#### Alternative flow

- 2a. Bad credentials: no account matches the username, or the password does not match the password the account holds;
  the system rejects the request.

#### Post condition(s)

- The user holds a valid token granting access to authorized features and resources.

---

### UC-003 - Initialize Root Admin

#### Description

On the first runtime the system creates the Root Admin account with a credential that authenticates nothing, then issues
and reveals a one-time Root Admin setup token. The operator exchanges that token for a personal password and an optional
email. Every start while setup is pending issues a fresh token and invalidates the previous one; once setup completes, a
start issues and reveals nothing.

#### Primary actor

- Admin

#### Parameters

- setup token — the one-time, expiring code the first start reveals; required.
- new password — the personal password the Root Admin chooses; required.
- email — the contact address the Root Admin chooses; optional.

#### Pre condition(s)

- The Root Admin's credential has not been set up yet.
- The reveal of a setup token is enabled while the system would issue one.

#### Trigger

- The operator starts the service with no Root Admin, or with a Root Admin whose setup grant is still unclaimed.

#### Happy path

1. The operator starts the service.
2. The system checks whether a Root Admin account exists; none does, so it creates the account, its unusable credential
   and one unclaimed setup grant together.
3. The system derives the setup token from the stored nonce and the site pepper, and prints the token and its QR code.
4. The operator submits the token, a new password and an optional email.
5. The system validates the token, the password and the email, replaces the Root Admin credential, stores the email and
   consumes the grant.
6. The system confirms that setup completed.

#### Alternative flow

- 2a. A Root Admin already exists and its setup grant is unclaimed: the system replaces the grant's nonce and expiry and
  reveals a new token, invalidating the old one.
- 2b. A Root Admin already exists and its setup grant is consumed or absent: the system starts normally and reveals
  nothing.
- 2c. The reveal is disabled while a token would be issued: startup fails, naming the setting and leaving the grant
  unchanged.
- 4a. The token is unknown, expired or already used: the system rejects the attempt and changes nothing.
- 4b. The password fails the credential policy: the system rejects the attempt and leaves the grant usable.
- 4c. Another account already holds the email: the system rejects the attempt and leaves the grant usable.
- 4d. The address or the process has spent its setup budget: the system refuses the attempt.

#### Post condition(s)

- A Root Admin account exists in the system.
- The Root Admin holds a personal credential and the optional email.
- The setup grant is consumed, and the setup token no longer authorizes anything.

---

### UC-024 - Administer User Permissions

#### Description

Allow an Admin to read and change what the resource-and-grant engine allows: the permission summary reports one caller's
role, grants and decision explanation; the resource permission reports a resource's visibility and stored grants; a
replacement stores a new visibility and a complete user grant set; and a share adds or revokes one viewer grant. There
is no per-user permission override — a user's authority is the grants stored on the resources it may reach.

#### Primary actor

- Admin

#### Parameters

- user — the account whose summary is read; required for a summary.
- resource — the resource whose permission is read, replaced or shared; required for the resource operations.
- grants — the complete user grant set stored on the resource; required for a replacement, where an empty set removes
  every user grant.
- share — the one user grant a share adds or revokes; required for a share.

#### Pre condition(s)

- The caller is authenticated.
- The caller reads its own summary, or holds ManagePermissions on the addressed user resource to read another caller's
  summary.
- The caller holds Share or ManagePermissions on the addressed resource to read its permission, ManagePermissions to
  replace it, and Share or ManagePermissions to share it.

#### Trigger

- The Admin submits a permission request for one user or one resource.

#### Happy path

1. The Admin submits a permission request for one user or one resource.
2. The system resolves the caller, the target user and the addressed resource from stored state.
3. The system decides the request through the resource-and-grant order: the root, the own-account read, a deny, an allow
   and the default deny.
4. The system applies the request: it reports the user's role and grants with the decision explanation, reports the
   resource's visibility and stored grants, replaces the visibility and the complete user grant set atomically, or adds
   or revokes one share.
5. The system returns the resulting representation.

#### Alternative flow

- 2a. The target user or the addressed resource does not exist; the system reports it as not found and stores nothing.
- 3a. The caller cannot discover the resource; the system reports it as not found and stores nothing.
- 3b. The caller can read the resource but may not change it; the system rejects the request and stores nothing.
- 4a. The submitted set names the Owner role, a role principal, an unknown user, a duplicate grant or an Admin child
  kind; the system rejects the request and leaves the previous set in place.
- 4b. The share names a role beyond Viewer or Downloader, or a grant that cannot be shared; the system rejects the
  request and stores nothing.

#### Post condition(s)

- A replacement stores exactly the submitted user grant set and visibility, or removes every user grant when the set is
  empty; the seeded role grants are never edited through the API.
- A share adds or revokes exactly one grant and leaves every other grant in place.
- The Root Admin never holds a stored grant.

## User

```puml
@startuml
left to right direction
skinparam style strictuml

actor "Admin" as Admin

package "User" {
  usecase "UC-001 - Create a user account" as UC001
  usecase "UC-005 - Delete a user account" as UC005
}

Admin --> UC001
Admin --> UC005
@enduml
```

### UC-001 - Create a User Account

#### Description

Allow an Administrator to create a new user in the system and assign the appropriate profile information.

#### Primary actor

- Admin

#### Parameters

- username — the account name of the new user; required.
- email — an optional contact address.
- password — the secret the new user authenticates with; required.
- role — the profile to grant the new user; required.

#### Pre condition(s)

- The caller is authenticated.

#### Trigger

- The Admin submits a user-creation request.

#### Happy path

1. The Admin submits a user-creation request.
2. The system validates the request.
3. The system verifies the caller may create the requested role: creating an Admin account needs the permission to
   create administrators, which the role defaults grant to the Root Admin only, while creating a Standard account needs
   the permission to create users, which they grant to Admin and Root.
4. The system verifies that no user already exists with the username or email.
5. The system secures the password and saves the new user with its credential.
6. The system returns the created account.

#### Alternative flow

- 2a. The request is invalid: a required value is missing or cannot be used; the system rejects the request and creates
  nothing.
- 3a. The caller does not hold the permission the requested role needs; the system rejects the request and creates
  nothing.

#### Post condition(s)

- A new user account and its credential exist in the system.
- Username and email remain unique across users.

---

### UC-005 - Delete User Account

#### Description

Allow an Administrator to remove a user account together with all the data it owns, and prevent the affected user from
accessing the system.

#### Primary actor

- Admin

#### Parameters

- user — the account to remove; required.

#### Pre condition(s)

- The caller is authenticated as an Admin.

#### Trigger

- The Admin submits a user-deletion request.

#### Happy path

1. The Admin submits a user-deletion request.
2. The system verifies the target user exists.
3. The system verifies the target user is not the Root Admin.
4. The system verifies the caller may delete the target account: deleting an Admin account needs the Root Admin's
   authority, and an Admin may delete only a Standard account.
5. The system deletes the galleries, playlists and unfinished upload sessions owned by the user, together with their
   dependent records.
6. The system removes every media record private to the user and the stored content behind it.
7. The system keeps media another user's resource or the shared catalogue still references and places it under the Root
   Admin's ownership.
8. The system deletes the account with its credential.
9. The system stops accepting the tokens issued to the deleted user.
10. The system confirms the deletion.

#### Alternative flow

- 1a. The caller is not an Admin; the system rejects the request.
- 2a. No user exists for the requested account; the system rejects the request.
- 3a. The target user is the Root Admin; the system rejects the request.
- 4a. The target is an Admin account and the caller is not the Root Admin; the system rejects the request.
- 4b. An Admin targets its own account; the system rejects the request, because that account is an Admin account.

#### Post condition(s)

- The user account and its credential no longer exist.
- Every gallery, playlist, unfinished upload session and dependent record owned by the user no longer exists.
- Every media record private to the user and the stored content behind it no longer exists.
- Media another user's resource or the shared catalogue still references remains available under the Root Admin's
  ownership.
- The deleted user cannot authenticate and any token it held is rejected.

## Library

### Gallery

```puml
@startuml
left to right direction
skinparam style strictuml

actor "Standard User" as StandardUser
actor "Admin" as Admin

package "Gallery" {
  usecase "UC-007 - Create a gallery" as UC007
  usecase "UC-008 - Browse galleries" as UC008
  usecase "UC-009 - Add an image to a gallery" as UC009
  usecase "UC-010 - Remove an image from a gallery" as UC010
  usecase "UC-011 - Remove a gallery" as UC011
  usecase "UC-020 - Add a video to a gallery" as UC020
  usecase "UC-021 - Remove a video from a gallery" as UC021
}

StandardUser --> UC007
Admin --> UC007
StandardUser --> UC008
Admin --> UC008
StandardUser --> UC009
Admin --> UC009
StandardUser --> UC010
Admin --> UC010
StandardUser --> UC011
Admin --> UC011
StandardUser --> UC020
Admin --> UC020
StandardUser --> UC021
Admin --> UC021
@enduml
```

#### UC-007 - Create a Gallery

##### Description

Allow an authenticated user to create a gallery they own to collect images and videos.

##### Primary actor

- Standard User
- Admin

##### Parameters

- name — the gallery name; required.
- visibility — whether other users may read the gallery; optional, private by default.

##### Pre condition(s)

- The caller is authenticated.

##### Trigger

- The caller submits a gallery-creation request.

##### Happy path

1. The caller submits a gallery-creation request.
2. The system trims and validates the name.
3. The system verifies the caller does not already own a gallery with the same name.
4. The system creates the gallery owned by the caller.
5. The system returns the created gallery.

##### Alternative flow

- 2a. The name cannot be used: it is empty, only whitespace, or too long; the system rejects the request and creates
  nothing.
- 3a. The caller already owns a gallery with the same name; the system rejects the request and creates nothing.

##### Post condition(s)

- A gallery owned by the caller exists.
- The new gallery holds no item.

---

#### UC-008 - Browse Galleries

##### Description

Allow an authenticated user to browse the galleries and items they may see.

##### Primary actor

- Standard User
- Admin

##### Parameters

- filter — an optional narrowing of the listing by name, visibility and owner.
- page — an optional position in the listing.
- gallery — the gallery to read, when reading one; optional.
- item — the item to read, when reading one; optional.

##### Pre condition(s)

- The caller is authenticated.

##### Trigger

- The caller asks to list the galleries it may see.
- The caller asks to read one gallery.
- The caller asks to list the items of one gallery.
- The caller asks to read one item of one gallery.

##### Happy path

1. The caller lists galleries, optionally filtering and paging.
2. The system returns every gallery the caller may see, each with its item count.
3. The caller requests one gallery by its identifier.
4. The system returns the gallery with its items in order.
5. The caller requests one item of the gallery.
6. The system returns the item with its media metadata.

##### Alternative flow

- 2a. The caller cannot read the requested gallery; the system reports it as not found, indistinguishable from a missing
  one. The Root Admin reads every gallery, including another user's private one.
- 3a. No gallery matches the requested identifier; the system reports it as not found.
- 5a. No item matching the requested identifier belongs to the gallery; the system rejects the request.

##### Post condition(s)

- The caller holds the requested galleries and items.

---

#### UC-009 - Add an Image to a Gallery

##### Description

Allow an authenticated user to append an image to a gallery they may contribute to.

##### Primary actor

- Standard User
- Admin

##### Parameters

- gallery — the gallery to append the image to; required.
- image — the image to append; required.

##### Pre condition(s)

- The caller is authenticated.

##### Trigger

- The caller submits a request to add an image to a gallery.

##### Happy path

1. The caller submits a request to add an image to a gallery.
2. The system verifies the caller may contribute to the gallery.
3. The system resolves the image and its backing file.
4. The system verifies the image is an orphan owned by the caller.
5. The system verifies the image is not already in a gallery.
6. The system appends the item at the next order position and makes the item the image's holder.
7. The system transfers the image and its backing file to the gallery's owner.
8. The system returns the created item.

##### Alternative flow

- 1a. The named medium is not an image; the system rejects the request.
- 2a. The caller cannot read the gallery; the system reports it as not found. The Root Admin contributes to every
  gallery.
- 2b. No gallery matches the requested identifier; the system reports it as not found.
- 3a. No image matches the requested identifier; the system rejects the request.
- 4a. The image is missing or the caller does not own the orphan; the system rejects the request and creates nothing,
  including when an administrator names another caller's upload.
- 5a. The image already has a holder; the system rejects the request and creates nothing.

##### Post condition(s)

- The gallery holds the new item at the next order position.
- The image's holder is this item, and the image and its backing file are owned by the gallery's owner.

---

#### UC-010 - Remove an Image from a Gallery

##### Description

Allow an authenticated user to remove an image from a gallery, permanently deleting the item and its medium, and — when
the caller may use the file — the backing file's record; the stored content is never deleted.

##### Primary actor

- Standard User
- Admin

##### Parameters

- gallery — the gallery to remove the image from; required.
- image — the image to remove; required.

##### Pre condition(s)

- The caller is authenticated.

##### Trigger

- The caller submits a request to remove an image from a gallery.

##### Happy path

1. The caller submits a removal request.
2. The system verifies the caller may remove items of the gallery.
3. The system locates the image's item within the gallery.
4. The system deletes the item and its image record, and the backing file's record when the caller may use it.
5. The system confirms the removal.

##### Alternative flow

- 2a. The caller cannot read the gallery; the system reports it as not found. The Root Admin contributes to every
  gallery.
- 2b. No gallery matches the requested identifier; the system reports it as not found.
- 3a. The image is not in the gallery named in the request; the system reports it as not found.

##### Post condition(s)

- The item and its image record no longer exist.
- The backing file's record no longer exists when the caller may use the file; the stored content never does.

---

#### UC-011 - Remove a Gallery

##### Description

Allow the owner or the Root Admin to delete a gallery together with its items, their media, and the backing files.

##### Primary actor

- Standard User
- Admin

##### Parameters

- gallery — the gallery to delete; required.

##### Pre condition(s)

- The caller is authenticated.

##### Trigger

- The caller submits a gallery-deletion request.

##### Happy path

1. The caller submits a request to delete a gallery.
2. The system verifies the gallery is not the default gallery.
3. The system verifies the caller may manage the gallery: the owner and the Root Admin may.
4. The system deletes every item, its image or video record, and its backing file.
5. The system deletes the gallery.
6. The system confirms the deletion.

##### Alternative flow

- 1a. No gallery matches the requested identifier, or the caller cannot read it; the system reports it as not found.
- 2a. The gallery is the default gallery; the system rejects the request.
- 3a. The caller can read the gallery but may not manage it; the system rejects the request and deletes nothing.

##### Post condition(s)

- The gallery, its items, their media, and their backing files no longer exist.

---

#### UC-020 - Add a Video to a Gallery

##### Description

Allow an authenticated user to append a video to a gallery they may contribute to.

##### Primary actor

- Standard User
- Admin

##### Parameters

- gallery — the gallery to append the video to; required.
- video — the video to append; required.

##### Pre condition(s)

- The caller is authenticated.

##### Trigger

- The caller submits a request to add a video to a gallery.

##### Happy path

1. The caller submits a request to add a video to a gallery.
2. The system verifies the caller may contribute to the gallery.
3. The system resolves the video and its backing file.
4. The system verifies the video is an orphan owned by the caller.
5. The system verifies the video is not already in a gallery.
6. The system appends the item at the next order position and makes the item the video's holder.
7. The system transfers the video and its backing file to the gallery's owner.
8. The system returns the created item.

##### Alternative flow

- 1a. The named medium is not a video; the system rejects the request.
- 2a. The caller cannot read the gallery; the system reports it as not found. The Root Admin contributes to every
  gallery.
- 2b. No gallery matches the requested identifier; the system reports it as not found.
- 3a. No video matches the requested identifier; the system rejects the request.
- 4a. The video is missing or the caller does not own the orphan; the system rejects the request and creates nothing,
  including when an administrator names another caller's upload.
- 5a. The video already has a holder; the system rejects the request and creates nothing.

##### Post condition(s)

- The gallery holds the new item at the next order position.
- The video's holder is this item, and the video and its backing file are owned by the gallery's owner.

---

#### UC-021 - Remove a Video from a Gallery

##### Description

Allow an authenticated user to remove a video from a gallery, permanently deleting the item and its medium, and — when
the caller may use the file — the backing file's record; the stored content is never deleted.

##### Primary actor

- Standard User
- Admin

##### Parameters

- gallery — the gallery to remove the video from; required.
- video — the video to remove; required.

##### Pre condition(s)

- The caller is authenticated.

##### Trigger

- The caller submits a request to remove a video from a gallery.

##### Happy path

1. The caller submits a removal request.
2. The system verifies the caller may remove items of the gallery.
3. The system locates the video's item within the gallery.
4. The system deletes the item and its video record, and the backing file's record when the caller may use it.
5. The system confirms the removal.

##### Alternative flow

- 2a. The caller cannot read the gallery; the system reports it as not found. The Root Admin contributes to every
  gallery.
- 2b. No gallery matches the requested identifier; the system reports it as not found.
- 3a. The video is not in the gallery named in the request; the system reports it as not found.

##### Post condition(s)

- The item and its video record no longer exist.
- The backing file's record no longer exists when the caller may use the file; the stored content never does.

### Music

```puml
@startuml
left to right direction
skinparam style strictuml

actor "Standard User" as StandardUser
actor "Admin" as Admin

package "Music" {
  usecase "UC-012 - Browse music albums" as UC012
  usecase "UC-013 - Create a music playlist" as UC013
  usecase "UC-014 - Browse music playlists" as UC014
  usecase "UC-015 - Update a music playlist" as UC015
  usecase "UC-016 - Add a track to a music playlist" as UC016
  usecase "UC-017 - Remove a track from a music playlist" as UC017
  usecase "UC-018 - Reorder the tracks of a music playlist" as UC018
  usecase "UC-019 - Delete a music playlist" as UC019
}

StandardUser --> UC012
Admin --> UC012
StandardUser --> UC013
Admin --> UC013
StandardUser --> UC014
Admin --> UC014
StandardUser --> UC015
Admin --> UC015
StandardUser --> UC016
Admin --> UC016
StandardUser --> UC017
Admin --> UC017
StandardUser --> UC018
Admin --> UC018
StandardUser --> UC019
Admin --> UC019
@enduml
```

#### UC-012 - Browse Music Albums

##### Description

Allow an authenticated user to browse the music albums the system holds, read each album's mediums, and read the tracks
each medium sequences.

##### Primary actor

- Standard User
- Admin

##### Parameters

- filter — an optional narrowing of the album collection.
- album — the album to read, when reading one; optional.
- medium — the medium to read, when reading one; optional.
- track — the track to read, when reading one; optional.

##### Pre condition(s)

- The caller is authenticated.

##### Trigger

- The caller asks to browse the music albums the system holds.
- The caller asks to read one album.
- The caller asks to read one medium of one album.
- The caller asks to list the tracks of one medium.
- The caller asks to read one track of one medium.

##### Happy path

1. The caller asks to browse the music albums the system holds.
2. The system verifies the caller's account still exists.
3. The system returns the matching albums with their identifier, name, release date, production type, genres, track
   count and mediums, each medium carrying its index, type and track count.
4. The caller asks to read one specific album.
5. The system verifies the album exists and returns it with the same details as in the listing.
6. The caller asks to browse one medium of one specific album.
7. The system verifies the album and medium exist and returns the medium.
8. The caller asks to browse the tracks of that medium.
9. The system verifies the album and medium exist and returns the medium's tracks in play order, each showing its
   position in the medium and the recording it places.
10. The caller requests one track of the medium by its position.
11. The system verifies the album, medium and track exist and returns the track.

##### Alternative flow

- 1a. A request filter is invalid (unknown, malformed or out of range); the system rejects the request.
- 4a. The album identifier is not valid; the system rejects the request.
- 4b. No album matches the requested identifier; the system rejects the request.
- 6a. The album identifier is not valid, or the medium index is not a valid index; the system rejects the request.
- 6b. No album matches the requested identifier, or the album has no medium at the requested index; the system rejects
  the request.
- 8a. The medium index or track index is not a valid index; the system rejects the request.
- 8b. No track of the medium matches the requested index; the system rejects the request.

##### Post condition(s)

- The caller is shown the requested albums, album, medium, medium tracks or track.

---

#### UC-013 - Create a Music Playlist

##### Description

Allow an authenticated user to create a playlist they own to collect and order music recordings.

##### Primary actor

- Standard User
- Admin

##### Parameters

- name — the playlist name; required.
- visibility — whether other users may read the playlist; optional, private by default.
- cover — an image to store as the playlist cover; optional.

##### Pre condition(s)

- The caller is authenticated.

##### Trigger

- The caller submits a playlist-creation request.

##### Happy path

1. The caller submits a playlist-creation request.
2. The system verifies the caller's account still exists.
3. The system trims and validates the name.
4. The system verifies the caller does not already own a playlist with the same name.
5. The system creates the playlist owned by the caller, private unless requested otherwise.
6. When the request names a cover image the caller may view, the system makes the playlist its holder and transfers the
   image and its backing file to the playlist's owner.
7. The system returns the created playlist.

##### Alternative flow

- 3a. The name cannot be used: it is empty, only whitespace, or too long; the system rejects the request and creates
  nothing.
- 4a. The caller already owns a playlist with the same name; the system rejects the request and creates nothing.
- 6a. The cover is missing, unreadable, already fixed to a different scope, or already backs another cover; the system
  rejects the request and creates nothing.

##### Post condition(s)

- A playlist owned by the caller exists and holds no track.
- A named cover image backs this playlist and is owned by the playlist's owner.

---

#### UC-014 - Browse Music Playlists

##### Description

Allow an authenticated user to list the playlists they may see, read one playlist, and read the tracks it sequences.

##### Primary actor

- Standard User
- Admin

##### Parameters

- filter — an optional narrowing of the listing by name, visibility and owner.
- page — an optional position in the listing.
- playlist — the playlist to read, when reading one; optional.
- position — the position of a track to read; optional.

##### Pre condition(s)

- The caller is authenticated.

##### Trigger

- The caller asks to list the music playlists it may see.
- The caller asks to read one playlist.
- The caller asks to list the tracks of one playlist.
- The caller asks to read one track of one playlist.

##### Happy path

1. The caller asks to list the music playlists it may see.
2. The system verifies the caller's account still exists, applies the requested filters, retains the playlists the
   caller can read and returns the requested page. The Root Admin sees every playlist, and a narrowed or widened
   authority changes the set.
3. The caller asks to read one specific playlist.
4. The system verifies the playlist exists and the caller can read it, and returns its metadata and the caller's
   readable tracks, re-indexed from zero in ascending order.
5. The caller requests one track of the playlist by its returned position.
6. The system verifies the playlist and the position, and returns the track when the caller may read the recording.

##### Alternative flow

- 1a. The request is unauthenticated; the system rejects the request.
- 1b. A request filter or page is invalid; the system rejects the request.
- 3a. The playlist reference is not valid; the system rejects the request.
- 3b. No playlist matches the reference, or the caller cannot read it; the system reports it as not found and does not
  distinguish the two cases.
- 4a. The playlist sequences a recording the caller may not read; the recording is absent from the returned tracks and
  from the reported track count.
- 5a. The track position is not valid; the system rejects the request.
- 5b. The playlist has no readable track at the requested position; the system reports it as not found.

##### Post condition(s)

- The caller is shown the requested playlists, or the playlist's readable track subset and the requested readable track.

---

#### UC-015 - Update a Music Playlist

##### Description

Allow the owner or the Root Admin to rename a playlist or change its visibility, and a caller who may moderate the
playlist to append a track.

##### Primary actor

- Standard User
- Admin

##### Parameters

- playlist — the playlist to update; required.
- name — the new playlist name; optional.
- visibility — the new visibility; optional.
- cover — the image to store as the playlist cover, or none to clear it; optional.
- track — a recording to append in the same request; optional.

##### Pre condition(s)

- The caller is authenticated and may read the playlist.

##### Trigger

- The caller submits an update to one of its playlists.

##### Happy path

1. The caller sends one or both changes for one of its playlists.
2. The system verifies the caller's account still exists and the playlist exists.
3. The system verifies the caller may manage the playlist's metadata, which the owner and the Root Admin may, and may
   moderate its tracks when the request appends one.
4. The system validates the new name and its per-owner uniqueness, when present.
5. When the request names a cover the caller may view, the system makes the playlist its holder and transfers the image
   and its backing file to the playlist's owner.
6. The system stores the changes, advances the last-modified time and returns the updated playlist.

##### Alternative flow

- 1a. The request is unauthenticated; the system rejects the request.
- 2a. The playlist reference is not valid; the system rejects the request.
- 2b. No playlist matches the reference, or the caller cannot read it; the system reports it as not found.
- 3a. The caller can read the playlist but may not manage its metadata, or may not moderate its tracks; the system
  rejects the whole request and applies nothing.
- 4a. The name cannot be used: it is empty, whitespace only or too long; the system rejects the request and applies
  nothing.
- 4b. The name is already used by another playlist the caller owns; the system rejects the request and applies nothing.
- 5a. The named cover is unreadable, already fixed to a different scope, or already backs another cover; the system
  rejects the request and applies nothing.

##### Post condition(s)

- The playlist carries the requested changes, and its last-modified time has advanced.
- A named cover image backs this playlist and is owned by the playlist's owner.

---

#### UC-016 - Add a Track to a Music Playlist

##### Description

Allow a caller who can read a playlist to append one occurrence of a shared music recording to it.

##### Primary actor

- Standard User
- Admin

##### Parameters

- playlist — the playlist to append to; required.
- recording — the music recording to append; required.

##### Pre condition(s)

- The caller is authenticated and can read the playlist.

##### Trigger

- The caller submits an addition of a recording to a playlist.

##### Happy path

1. The caller asks to add an existing recording that is not already in the playlist.
2. The system verifies the caller's account still exists and the playlist exists.
3. The system verifies the caller can read the playlist.
4. The system verifies the recording exists and is not already present.
5. The system appends the track after the last one, advances the last-modified time and returns the updated playlist.

##### Alternative flow

- 1a. The request is unauthenticated; the system rejects the request.
- 2a. The playlist reference is not valid; the system rejects the request.
- 2b. No playlist matches the reference, or the caller cannot read it; the system reports it as not found.
- 3a. The request also asks for an owner-only change and the caller is not the owner; the system rejects the request and
  applies neither change.
- 4a. The recording does not exist; the system rejects the request and applies nothing.
- 4b. The recording already appears in the playlist; the system rejects the request and applies nothing.
- 5a. Another change to the playlist lands first; the system rejects the request and nothing is applied. The caller may
  try again.

##### Post condition(s)

- The playlist sequences one more recording occurrence, and its last-modified time has advanced.

---

#### UC-017 - Remove a Track from a Music Playlist

##### Description

Allow a caller who can read a playlist to remove one of its track occurrences.

##### Primary actor

- Standard User
- Admin

##### Parameters

- playlist — the playlist to remove the track from; required.
- position — the position of the track to remove; required.

##### Pre condition(s)

- The caller is authenticated and can read the playlist.

##### Trigger

- The caller submits a removal of one track of a playlist.

##### Happy path

1. The caller asks to remove a track by its position in the order.
2. The system verifies the caller's account still exists and the playlist exists.
3. The system verifies the caller can read the playlist and the track position exists.
4. The system removes the track, advances the last-modified time and confirms the deletion.

##### Alternative flow

- 1a. The request is unauthenticated; the system rejects the request.
- 1b. The playlist reference or track position is malformed; the system rejects the request.
- 2a. No playlist matches the reference, or the caller cannot read it; the system reports it as not found.
- 3a. The playlist has no track at the requested position; the system reports it as not found.

##### Post condition(s)

- The addressed track no longer exists, the remaining positions are unchanged, and the shared recording survives.

---

#### UC-018 - Reorder the Tracks of a Music Playlist

##### Description

Allow a caller who can read a playlist to replace its track order with a requested permutation.

##### Primary actor

- Standard User
- Admin

##### Parameters

- playlist — the playlist to reorder; required.
- order — the requested order of its tracks; required.

##### Pre condition(s)

- The caller is authenticated and can read the playlist.

##### Trigger

- The caller submits a new track order for a playlist.

##### Happy path

1. The caller sends every current track exactly once in a new order.
2. The system verifies the caller's account still exists and the playlist exists.
3. The system verifies the caller can read the playlist and the order is complete.
4. The system applies the order, advances the last-modified time and returns the reordered playlist.

##### Alternative flow

- 1a. The request is unauthenticated; the system rejects the request.
- 1b. The playlist reference is malformed or the request cannot be understood; the system rejects the request.
- 2a. No playlist matches the reference, or the caller cannot read it; the system reports it as not found.
- 3a. The order omits a current track, repeats a track or names an unknown track; the system rejects the request and
  leaves the order unchanged.

##### Post condition(s)

- The playlist tracks appear in the requested order with no gaps.

---

#### UC-019 - Delete a Music Playlist

##### Description

Allow the owner or the Root Admin to delete a playlist and its track placements.

##### Primary actor

- Standard User
- Admin

##### Parameters

- playlist — the playlist to delete; required.

##### Pre condition(s)

- The caller is authenticated and may read the playlist.

##### Trigger

- The caller submits a deletion of one of its playlists.

##### Happy path

1. The caller deletes one of its playlists.
2. The system verifies the caller's account still exists and the playlist exists.
3. The system verifies the caller may manage the playlist's metadata, which the owner and the Root Admin may, and may
   moderate its tracks when the request appends one.
4. The system deletes the playlist and its track placements and confirms the removal.

##### Alternative flow

- 1a. The request is unauthenticated; the system rejects the request.
- 1b. The playlist reference is malformed; the system rejects the request.
- 2a. No playlist matches the reference, or the caller cannot read it; the system reports it as not found.
- 3a. The caller can read the playlist but may not manage it; the system rejects the request and deletes nothing.

##### Post condition(s)

- The playlist and its track placements no longer exist; the recordings, audio and files it referenced still exist.

### Video

```puml
@startuml
left to right direction
skinparam style strictuml

actor "Standard User" as StandardUser
actor "Admin" as Admin

package "Video" {
  usecase "UC-022 - Browse movies" as UC022
  usecase "UC-023 - Browse series" as UC023
  usecase "UC-025 - Identify video metadata" as UC025
  usecase "UC-026 - Write movie metadata" as UC026
  usecase "UC-027 - Write series metadata" as UC027
  usecase "UC-028 - Write season metadata" as UC028
  usecase "UC-029 - Write episode metadata" as UC029
  usecase "UC-030 - Apply external video metadata" as UC030
}

StandardUser --> UC022
Admin --> UC022
StandardUser --> UC023
Admin --> UC023
StandardUser --> UC025
Admin --> UC025
Admin --> UC026
Admin --> UC027
Admin --> UC028
Admin --> UC029
Admin --> UC030
@enduml
```

#### UC-022 - Browse Movies

##### Description

Allow an authenticated user to browse the films the system holds and read one film's details, its genres and the video
that backs it.

##### Primary actor

- Standard User
- Admin

##### Parameters

- filter — an optional narrowing of the film listing by name.
- page — an optional position in the film listing.
- film — the film to read, when reading one; optional.

##### Pre condition(s)

- The caller is authenticated.

##### Trigger

- The caller asks to list the films the system holds.
- The caller asks to read one film.

##### Happy path

1. The caller asks to list the films the system holds, optionally narrowing the listing by name and choosing the page.
2. The system verifies the caller's account still exists and returns the matching films the caller may read in a stable
   order, each with its genres and the video that backs it.
3. The caller asks to read one film by its reference.
4. The system verifies the film exists and the caller may read it, and returns its details, its genres and the video
   that backs it.

##### Alternative flow

- 1a. The request is unauthenticated; the system rejects the request.
- 1b. The requested page cannot be honoured; the system rejects the request.
- 3a. The film reference is not valid; the system rejects the request.
- 3b. No film matches the reference, or the caller may not read it; the system reports it as not found, without
  distinguishing the two cases.

##### Post condition(s)

- The caller is shown the requested films, or the requested film, as the system holds them.

---

#### UC-023 - Browse Series

##### Description

Allow an authenticated user to browse the shows the system holds and navigate a show's seasons and episodes, reading
each level's details and the video behind each episode.

##### Primary actor

- Standard User
- Admin

##### Parameters

- filter — an optional narrowing of the show listing by name.
- page — an optional position in the show listing.
- show — the show to read, when reading one; optional.
- season — the season to read, when reading one; optional.
- episode — the episode to read, when reading one; optional.

##### Pre condition(s)

- The caller is authenticated.

##### Trigger

- The caller asks to list the shows the system holds.
- The caller asks to read one show.
- The caller asks to read one season of a show.
- The caller asks to list the episodes of one season.
- The caller asks to read one episode of a season.

##### Happy path

1. The caller asks to list the shows the system holds, optionally narrowing the listing by name and choosing the page.
2. The system verifies the caller's account still exists and returns the matching shows the caller may read in a stable
   order, each with its reference and name as a navigation index.
3. The caller asks to read one show by its reference.
4. The system verifies the show exists and the caller may read it, and returns its details, its genres and each season's
   summary in season order.
5. The caller asks to read one season of the show by its position.
6. The system verifies the show and the season, and returns the season's details and its episode count.
7. The caller asks to list the episodes of one season.
8. The system verifies the show and the season, and returns the season's episodes in episode order, each with the video
   behind it.
9. The caller asks to read one episode by its position in the season.
10. The system verifies the show, the season and the episode, and returns the episode's details and the video behind it.

##### Alternative flow

- 1a. The request is unauthenticated; the system rejects the request.
- 1b. The requested page cannot be honoured; the system rejects the request.
- 3a. The show reference is not valid; the system rejects the request.
- 3b. No show matches the reference, or the caller may not read it; the system reports it as not found, without
  distinguishing the two cases.
- 5a. The season position is not valid; the system rejects the request.
- 5b. The show holds no season at the requested position; the system reports it as not found.
- 9a. The episode position is not valid; the system rejects the request.
- 9b. The season holds no episode at the requested position; the system reports it as not found.

##### Post condition(s)

- The caller is shown the requested shows, show, season, episodes, or episode, as the system holds them.

---

#### UC-025 - Identify Video Metadata

##### Description

Allow an authenticated user to ask the configured video metadata provider about a film, a show or an episode, and to
receive the provider's candidates or the provider-independent metadata document.

##### Primary actor

- Standard User
- Admin

##### Parameters

- name — the media name the caller wants identified.
- provider — the provider that issued a reference, when resolving one.
- reference — the identifier the provider issued.
- season — the season position, when resolving an episode; optional, required with the episode position.
- episode — the episode position, when resolving an episode; optional, required with the season position.

##### Pre condition(s)

- The caller is authenticated and the library is open to the caller.

##### Trigger

- The caller asks to identify a film or a show by name.
- The caller asks to resolve a provider reference to a film, a show or an episode.

##### Happy path

1. The caller asks to identify a film or a show by name, or to resolve a provider reference under the film or show
   route.
2. The system verifies the caller's account still exists and the caller may read the library.
3. The system interprets the name into queries for each media kind, or builds the target from the reference and the
   optional position, and asks only the configured video metadata provider.
4. The system returns the provider's candidates of the first query that yields any, or the provider-independent metadata
   document of the resolved work.

##### Alternative flow

- 1a. The request is unauthenticated; the system rejects the request.
- 2a. The caller's account no longer exists; the system rejects the request.
- 2b. The library is closed to the caller; the system reports the surface as not found.
- 3a. The name is empty, or only one of the season and episode positions is supplied, or a position is out of range; the
  system rejects the request.
- 3b. The provider named in the request is not one the system serves; the system reports it as not found.
- 3c. The provider does not know the reference, or reports another kind or another episode position than the one
  addressed; the system rejects the request rather than publishing another work's metadata.
- 3d. No video metadata provider is configured; the system reports identification as unavailable, distinct from a search
  that found no candidate.
- 3e. The configured provider fails; the system reports the failure and asks no other provider for the reference.

##### Post condition(s)

- The caller is shown the provider's candidates or the metadata document of the requested work; the system persists
  nothing.

---

#### UC-026 - Write Movie Metadata

##### Description

Allow an administrator to create a film from a video and to correct a film's metadata without changing the video behind
it.

##### Primary actor

- Admin

##### Parameters

- video — the video that backs the new film.
- film — the film to change, when changing one.
- name — the film's name.
- plot — the film's plot summary, when known.
- release date — the film's release date, when known.
- country — the film's country of origin, when known.
- genres — the film's genres, when known.
- cover — the film's artwork, when known.

##### Pre condition(s)

- The caller is authenticated and may manage the whole library.

##### Trigger

- The caller asks to create a film from a video.
- The caller asks to correct one film's metadata.

##### Happy path

1. The caller submits a video and the film's metadata.
2. The system returns the film already backed by that video unchanged when one exists, or stores a new film otherwise.
3. The caller submits corrections to one film's metadata.
4. The system stores the named values, keeps every value the caller leaves unmentioned, and clears every optional value
   the caller clears.

##### Alternative flow

- 1a. The request is unauthenticated; the system rejects the request.
- 2a. The video does not exist, the name is empty, a genre is empty, the date is malformed or the country is not a
  two-letter code; the system rejects the request and stores nothing.
- 2b. The video already backs another film or an episode; the system reports the conflict and stores nothing.
- 2c. The cover is not library artwork, or the caller may not view it; the system reports the conflict and stores
  nothing.
- 3a. The film does not exist or the caller may not see it; the system reports it as not found, without distinguishing
  the two cases.
- 3b. The caller may see the film but may not manage the library; the system refuses the change and stores nothing.

##### Post condition(s)

- The film exists with the submitted metadata, or the corrected film is stored with the video behind it unchanged.

---

#### UC-027 - Write Series Metadata

##### Description

Allow an administrator to create a show and to correct a show's metadata without changing its seasons or episodes.

##### Primary actor

- Admin

##### Parameters

- show — the show to create, or the show to change when changing one.
- name — the show's name.
- plot — the show's plot summary, when known.
- first air date — the date the show first aired, when known.
- country — the show's country of origin, when known.
- genres — the show's genres, when known.
- cover — the show's artwork, when known.

##### Pre condition(s)

- The caller is authenticated and may manage the whole library.

##### Trigger

- The caller asks to create a show.
- The caller asks to correct one show's metadata.

##### Happy path

1. The caller submits a show's metadata.
2. The system stores a new show with no seasons.
3. The caller submits corrections to one show's metadata.
4. The system stores the named values, keeps every value the caller leaves unmentioned, and clears every optional value
   the caller clears, leaving every season and episode untouched.

##### Alternative flow

- 1a. The request is unauthenticated; the system rejects the request.
- 2a. The name is empty, a genre is empty, the date is malformed or the country is not a two-letter code; the system
  rejects the request and stores nothing.
- 2b. The cover is not library artwork, or the caller may not view it; the system reports the conflict and stores
  nothing.
- 2c. Another show already carries the same name; the system stores a second show rather than refusing.
- 3a. The show does not exist or the caller may not see it; the system reports it as not found, without distinguishing
  the two cases.
- 3b. The caller may see the show but may not manage the library; the system refuses the change and stores nothing.

##### Post condition(s)

- The show exists with the submitted metadata, or the corrected show is stored with its seasons and episodes unchanged.

---

#### UC-028 - Write Season Metadata

##### Description

Allow an administrator to create or replace a season of a show and to correct one season's name or artwork without
changing its episodes.

##### Primary actor

- Admin

##### Parameters

- show — the show holding the season.
- season position — the season's position within the show.
- name — the season's name, when known.
- cover — the season's artwork, when known.

##### Pre condition(s)

- The caller is authenticated and may manage the whole library.

##### Trigger

- The caller asks to create or replace a season at a position.
- The caller asks to correct one season's name or artwork.

##### Happy path

1. The caller submits a season position and its name or artwork.
2. The system stores a new season at a free position or replaces the season at an occupied one, keeping the episodes it
   already holds.
3. The caller submits a correction to one season's name or artwork.
4. The system stores the named values, keeps every value the caller leaves unmentioned, clears every optional value the
   caller clears, and leaves the season's episodes untouched.

##### Alternative flow

- 1a. The request is unauthenticated; the system rejects the request.
- 2a. The show does not exist, or the position is outside the accepted range; the system reports it as not found or
  rejects the request and stores nothing.
- 2b. The cover is not library artwork, or the caller may not view it; the system reports the conflict and stores
  nothing.
- 2c. The caller may not see the show, or may see it but may not manage the library; the system reports it as not found
  or refuses the change and stores nothing.

##### Post condition(s)

- The season exists at the submitted position with the submitted metadata and its episodes unchanged.

---

#### UC-029 - Write Episode Metadata

##### Description

Allow an administrator to create or replace an episode of a season and to correct one episode's metadata without
changing the video behind it.

##### Primary actor

- Admin

##### Parameters

- show — the show holding the season.
- season position — the season's position within the show.
- episode position — the episode's position within the season.
- video — the video that backs the episode, when creating or replacing one.
- name — the episode's name.
- plot — the episode's plot summary, when known.
- air date — the date the episode first aired, when known.

##### Pre condition(s)

- The caller is authenticated and may manage the whole library.

##### Trigger

- The caller asks to create or replace an episode at a position.
- The caller asks to correct one episode's metadata.

##### Happy path

1. The caller submits an episode position, a video and the episode's metadata.
2. The system stores a new episode at a free position or replaces the episode at an occupied one, using the video the
   caller names.
3. The caller submits corrections to one episode's metadata.
4. The system stores the named values, keeps every value the caller leaves unmentioned, clears an air date the caller
   clears, and leaves the video behind the episode untouched.

##### Alternative flow

- 1a. The request is unauthenticated; the system rejects the request.
- 2a. The show or season does not exist, or a position is outside the accepted range; the system reports it as not found
  or rejects the request and stores nothing.
- 2b. The video does not exist, the name is empty or the date is malformed; the system rejects the request and stores
  nothing.
- 2c. The video already backs another film or episode; the system reports the conflict and stores nothing.
- 3a. The episode does not exist, the caller may not see the show, or the caller may see it but may not manage the
  library; the system reports it as not found or refuses the change and stores nothing.

##### Post condition(s)

- The episode exists at the submitted position with the submitted metadata and a video behind it.

---

#### UC-030 - Apply External Video Metadata

##### Description

Allow an administrator to replace a film's, a show's or an episode's metadata with the metadata an external provider
reports for a reference the administrator supplies.

##### Primary actor

- Admin

##### Parameters

- film, show or episode — the catalogue entry to rewrite.
- provider — the provider holding the reference.
- reference — the provider's identifier for the work.
- season position and episode position — the addressed episode, when rewriting one.

##### Pre condition(s)

- The caller is authenticated and may manage the whole library.
- A video metadata provider is configured.

##### Trigger

- The caller asks to apply a provider reference to a film, a show or an episode.

##### Happy path

1. The caller submits a provider reference for one film, show or episode.
2. The system resolves the reference through that provider.
3. The system replaces the entry's name, plot, date, country and genres with the reported values.
4. The system returns the rewritten entry, keeping the artwork and the video behind it.

##### Alternative flow

- 1a. The request is unauthenticated; the system rejects the request.
- 2a. The named provider is not one the system serves for video; the system rejects the request.
- 2b. The provider does not know the reference, or reports another kind than the entry addressed; the system reports it
  as not found or rejects the request and writes nothing.
- 2c. The provider reports another episode position than the one addressed; the system rejects the request and writes
  nothing.
- 2d. No provider is configured, or the provider fails; the system reports the failure and writes nothing.
- 3a. The reference resolves no date, country or genre; the system clears the stored value.
- 3b. The entry does not exist or the caller may not see it; the system reports it as not found.
- 3c. The caller may see the entry but may not manage the library; the system refuses the write and applies nothing.
- 3d. A show apply never creates a season or an episode.

##### Post condition(s)

- The addressed entry carries the provider's metadata, with its artwork, seasons, episodes and backing video unchanged.

## Configuration

```puml
@startuml
left to right direction
skinparam style strictuml

actor "Admin" as Admin

package "Configuration" {
  usecase "UC-004 - Load the configuration" as UC004
}

Admin --> UC004
@enduml
```

### UC-004 - Load Configuration

#### Description

On every start the system resolves a complete application configuration from the built-in defaults, the optional
configuration file and the environment, writes the default configuration file when none exists, and reports which
settings the environment overrode.

#### Primary actor

- Admin

#### Parameters

None — the event carries no data.

#### Pre condition(s)

- The caller is the Root Admin.
- The instance state has been established.

#### Trigger

- The Root Admin starts the service.

#### Happy path

1. The system notices that no configuration file exists and writes the complete default file.
2. The system resolves the configuration: the built-in defaults are overridden by the file.
3. The system applies every environment override that names a setting over the result, and records the setting it
   applied.
4. The system returns the complete configuration to the runtime and reports the settings the environment overrode.

#### Alternative flow

- 1a. A configuration file already exists: the system leaves it untouched, including an empty or partial file, and every
  setting it omits takes its default.
- 2a. A setting in the file is unknown or malformed: startup fails naming the setting instead of substituting a default.
- 3a. A variable names an unknown setting: the system discards it silently.
- 3b. A variable is malformed: startup fails naming the variable and never its value.

#### Post condition(s)

- A complete configuration file exists.
- The runtime holds an immutable configuration to wire its dependencies.

## Asset

```puml
@startuml
left to right direction
skinparam style strictuml

actor "Standard User" as StandardUser

package "Asset" {
  usecase "UC-006 - Upload a media file" as UC006
  usecase "UC-031 - Read an asset's content" as UC031
  usecase "UC-032 - Browse stored files" as UC032
}

StandardUser --> UC006
StandardUser --> UC031
StandardUser --> UC032
@enduml
```

### UC-006 - Upload Media File

#### Description

Allow a user to upload a supported media file to the service for storage, processing, cataloging, and distribution. The
upload is resumable and chunked, so it spans several requests. The caller declares the media kind, and that declaration
is authoritative: the system confirms the content belongs to it and never reclassifies the file.

#### Primary actor

- Standard User

#### Parameters

- media file — the content to upload; required.
- media kind — the declared kind of the content; required.
- fingerprint — the caller's declaration of the content fingerprint; required.

#### Pre condition(s)

- The caller is authenticated.
- The media library is available.

#### Trigger

- The user starts an upload.

#### Happy path

1. The user starts an upload, declaring the media file's kind, name, size and fingerprint.
2. The system checks the declared media kind is supported.
3. The system opens an upload session with a fixed chunk size and an expiry instant.
4. The user sends each chunk of the content.
5. Once every chunk arrived, the user completes the upload.
6. The system sets the session aside for verification, so no further chunk is accepted.
7. The system verifies the whole-file fingerprint against the declared one.
8. The system confirms the content belongs to the declared media kind.
9. The system stores the file and saves its record together with the media record the declared kind requires, bound to
   the caller.
10. The system returns the created file record.

#### Alternative flow

- 1a. The declared file name is unsafe or longer than the library can store; the system rejects the request, starts no
  session and stores nothing.
- 2a. The media kind is unsupported; the system rejects the request, starts no session and stores nothing.
- 2b. The media library is unavailable; the system rejects the request, starts no session and stores nothing.
- 4a. A chunk is sent after the session expired; the system rejects the request, stores nothing and removes the session
  and its content.
- 4b. The user cancels the upload; the system removes the session and its content and leaves any completed file
  untouched.
- 4c. The user cancels a finished or verifying upload; the system rejects the request and leaves the file untouched.
- 5a. Not every chunk arrived; the system rejects the request and stores nothing.
- 5b. A chunk is sent while the session is being verified; the system rejects the request and stores nothing.
- 7a. The fingerprint does not match the declared one; the system rejects the request, stores nothing and makes the
  session available again.
- 8a. The content does not belong to the declared media kind; the system rejects the request, stores nothing and makes
  the session available again.
- 9a. The caller already owns a file with the same fingerprint; the system verifies the uploaded content and returns the
  existing file record, storing nothing new and leaving the upload unfinished.

#### Post condition(s)

- The file is stored under a unique path.
- A file record bound to the caller exists with its declared media kind, verified fingerprint and private visibility.
- A media record matching the declared kind — image, video or audio — exists with its probed measurements; a measurement
  the content does not report is absent rather than fabricated.
- A finished upload keeps its identity: completing it again returns the caller's file.
- An abandoned or expired upload leaves neither a session nor staged content behind.

### UC-031 - Read an asset's content

#### Description

Allow a caller to read the content of one stored item. The caller may address the stored item directly or one of its
typed views, and may ask for the whole content or one portion of it. Every request authenticates with the caller's
session token and is decided afresh; the route's action is View for an image, Stream for an audio or a video, and
Download for a file.

#### Primary actor

- Standard User

#### Parameters

- asset — the stored item whose content is read; required.
- range — the portion requested, from a starting and ending position or to the end; optional.
- condition — the version the caller already holds; optional.

#### Pre condition(s)

- The caller is authenticated.
- The media library is available.

#### Trigger

- The caller requests the content of an asset.

#### Happy path

1. The caller requests the content of an asset, optionally naming a portion and a version it already holds.
2. The system authorizes the read through the resource that owns the asset, deciding the route's action.
3. The system reads the stored content in bounded pieces without holding it whole.
4. The system returns the whole content, or the requested portion.
5. The system reports the stored media kind, its length and the version details the item carries.
6. A request for the details only returns them without the content.

#### Alternative flow

- 1a. The caller names the version it already holds; the system reports the content unchanged and returns no content.
- 1b. The caller names a portion conditioned on a different version; the system returns the whole content instead of the
  portion.
- 2a. The asset does not exist, or the caller cannot discover it; the system reports it as unavailable and reads no
  content.
- 2b. The caller can discover the asset but the route's action refuses; the system reports the refusal and reads no
  content.
- 3a. The media library is absent; the system reports the storage as unavailable without an authorization read.
- 3b. The record exists but its content is absent while the library is present; the system reports an internal failure
  and the next reconciliation removes the record.
- 4a. The requested portion starts past the end of the content; the system reports the portion as unsatisfiable.

#### Post condition(s)

- The caller receives the requested content, or an outcome that tells unchanged, unsatisfiable, gone and
  storage-unavailable apart.
- No content is assembled whole in memory.

### UC-032 - Browse stored files

#### Description

Allow a caller to browse the stored files it may discover, optionally narrowed to exactly one root-relative path. The
listing returns a page of the records the caller's action on each file admits, with the navigation links of the page; a
record the caller may not discover is absent from the page rather than reported as a refusal.

#### Primary actor

- Standard User

#### Parameters

- path — the exact root-relative path whose record is requested; optional.
- page — the page size and the offset into the collection; optional.

#### Pre condition(s)

- The caller is authenticated.
- The media library is available.

#### Trigger

- The caller lists the stored files.

#### Happy path

1. The caller lists the stored-file collection, optionally naming one exact path and a page.
2. The system decides discovery on each stored file's resource and keeps the records the caller may discover.
3. The system returns the page's records with the collection's navigation links.
4. Naming an exact path returns at most the one record that path addresses.

#### Alternative flow

- 1a. The path only starts like a stored path and addresses no record; the system returns an empty page.
- 1b. No stored file is discoverable by the caller; the system returns an empty page with its links.
- 2a. A stored file exists but the caller may not discover it; the system omits it from the page and reports no denial.

#### Post condition(s)

- The caller holds only the records it may discover, in the order the collection defines.
- No content bytes are read and no record is changed.
