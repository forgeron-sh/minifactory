# MIS-0105 contract (all milestones)

Test files: `view/forge_tests.rs` (m1), `view/home_tests.rs` (m2), `view/pacing_tests.rs` (m3).

| Requirement | Variants | Test |
| --- | --- | --- |
| forge same cells for same width, height, moment | several sizes, five moments, empty sizes | forge_tests::the_same_width_height_and_moment_give_the_same_cells |
| top-left and top-right 20x5 hotter than bottom middle 20 on 200x50 | both corners, five moments, mean over moments | forge_tests::the_top_corners_... |
| banner 5 rows GEO5 at 120, 3 rows BANNER at 100, ASCII words | edge 110 and 109, ASCII at any width | forge_tests::the_banner_has_three_faces |
| band at a known moment | middle, base steps, period 5 s | forge_tests::the_band_of_heat_... |
| ramp characters, ASCII ramp, faint step | both sets | forge_tests::the_ramp_is_... |
| no forge character in the two cards at 200x50 | Needs you, Running now, empty and filled lists, 120x40 too | home_tests |
| Forge background off: no ramp character outside banner, line, counts, cards | 120x40, 200x50 | home_tests |
| Motion off: two frames a second apart identical | fake clock | pacing_tests |
| Home 25..30 frames in 1 s, Missions 10..12, no Motion only on key/read | Home, Missions, motion off | pacing_tests |
| 3 reads in 6 s on Home and Missions | both pages | pacing_tests |
| centred block, line and blank rows go when it does not fit; 120x40 / 200x50 / motion off / backdrop off | | home_tests |

Rulings: reads counted after the initial one, in (0, 6] s. Frames counted in [0, 1) s of the page's first frame.
