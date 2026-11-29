-- Removes or repairs every upload session whose stored file name is unsafe: a
-- name carrying a NUL byte, or one whose promoted component cannot fit the
-- 255-byte file-system limit.
--
-- The promoted file is named `{upload_id}_{file_name}`. `NumericID` is an
-- `i64`, so its widest form is 19 digits and a name of at most 255 - 1 - 19 =
-- 235 bytes fits for every identifier. A 236-254-byte name can still be
-- promoted when the identifier is shorter, so the bound is not the whole
-- story:
--
-- * An unfinished session has no promoted `file` row yet; an unsafe name can
--   never be promoted, so the session (and its `resource` row) is deleted.
-- * A finished session's `upload_id` is embedded in its promoted `file.path`,
--   and `SCN-UPLOAD-014-B` reserves that identifier: deleting the row would
--   free a rowid SQLite re-issues, and a later session taking it could
--   overwrite the existing library file. The finished row is repaired in
--   place instead, with a name of at most 26 bytes (`upload-` plus the
--   widest identifier) that the constructor accepts; its identifier, `file`
--   row and resource survive, so a completion replay still answers `200`.
--
-- `length()` counts characters on a `TEXT` value while the bound is bytes, so
-- the length test casts to `BLOB`; the NUL test casts too, so the needle is a
-- byte literal and does not depend on TEXT handling.
--
-- `upload_chunk` cascades from its parent key (`fk_upload_chunk_upload ...
-- ON DELETE CASCADE`); `resource` has no foreign key to `upload`, so its rows
-- are deleted explicitly, mirroring the reaper (`reap_uploads.rs`).
--
-- The staged files of the deleted identifiers cannot be removed by SQL
-- (`PERS-015`); the reaper's orphan phase removes staging content no session
-- owns (`REQ-UPLOAD-015`), so `data/uploads` may retain them until it runs.
--
-- Neither the deletion nor the repair is reversible: the `.down.sql` restores
-- nothing.
UPDATE upload
SET file_name = 'upload-' || upload_id
WHERE
    is_finished = 1
    AND (
        instr(cast(file_name AS BLOB), x'00') > 0
        OR length(cast(file_name AS BLOB)) > 235
    );

DELETE FROM resource
WHERE
    kind = 'UPLOAD'
    AND entity_id IN (
        SELECT upload_id
        FROM upload
        WHERE
            is_finished = 0
            AND (
                instr(cast(file_name AS BLOB), x'00') > 0
                OR length(cast(file_name AS BLOB)) > 235
            )
    );

DELETE FROM upload
WHERE
    is_finished = 0
    AND (
        instr(cast(file_name AS BLOB), x'00') > 0
        OR length(cast(file_name AS BLOB)) > 235
    );
