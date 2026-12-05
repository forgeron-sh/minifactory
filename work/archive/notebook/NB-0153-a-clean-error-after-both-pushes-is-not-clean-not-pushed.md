+++
id = "NB-0153"
status = "fixed"
source = "MIS-0045 review 1, note 2"
file = "crates/minifactory-store/src/transport.rs"
commit = "65aa101"
kind = "trap"
actor = "plausible misuse"
evidence = "read only"
disposition = "MIS-0095"
+++

In `push_clean`, `self.cleaned_drives()?` runs after the drive ref and this drive's content deletion succeeded. If it errors, the clean returns a plain store error instead of `CleanNotPushed`, though both pushes are done. Not reproduced.

A later mission would map that error to success, as the following push is. One line.
