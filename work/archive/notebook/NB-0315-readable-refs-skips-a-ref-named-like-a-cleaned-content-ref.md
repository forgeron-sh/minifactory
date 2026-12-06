+++
id = "NB-0315"
status = "open"
source = "MIS-0095 review 1, note 1"
file = "crates/minifactory-store/src/transport.rs"
commit = "a554c8b"
kind = "defect"
actor = "crafted"
evidence = "reproduced"
disposition = "none"
+++

`readable_refs` skips a ref that fails to parse when its error text contains the name of a cleaned drive's content ref, as a substring. So a broken loose file at a ref whose name starts with that name, such as `refs/minifactory/drive-content/DRV-0001-old` or `DRV-0001.bak` with DRV-0001 cleaned, is skipped too, and `push` and `sync` succeed. Reproduced from a scratch crate: both return `Ok(())`; when the authority already held `DRV-0001-old`, it still holds it after the push, so nothing was lost. Read literally, the Review focus "a broken ref anywhere else still blocks `push` and `sync`" is false for that name. No command writes such a name, so it is outside the line's input class.

Compare the ref name exactly: recover the path from the error, or check the cleaned refs' files before listing. Small and cheap.
