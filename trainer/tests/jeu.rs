//! Against the player's own copy of the game, only read: `CTA_GAME_EXE=<game_scarlett_master.exe>`. Skipped without.

use cta_trainer::mem::Head;
use cta_trainer::{game, natives, places, places::Site, search};

#[test]
fn everything_the_menu_uses_is_in_the_game_once() {
    let Some(path) = std::env::var_os("CTA_GAME_EXE") else { return println!("SKIP: CTA_GAME_EXE is not set") };
    let file = std::fs::read(path).unwrap();
    let head = Head::parse(&file).expect("a program");
    assert!(head.known(), "not 1.0.2.1: {:#x} {:#x}", head.time, head.size);
    let found = search(&head, |s| {
        let mut b = vec![0; s.size];
        let n = s.size.min(s.file_size);
        b[..n].copy_from_slice(&file[s.file_at..s.file_at + n]);
        b
    });
    assert_eq!(found.sites.missing, Vec::<String>::new());
    assert_eq!(found.sites.count(), places::SITES);
    let lost: Vec<_> = natives::USED.iter().filter(|(_, h)| found.natives.find(*h).is_none()).map(|(n, _)| *n).collect();
    println!("{} natives; used {}; lost {lost:?}", found.natives.len(), natives::USED.len());
    assert!(lost.is_empty(), "{lost:?}");
    // The call can be changed at once: it is within sixteen bytes.
    let call = found.sites.get(Site::HookCall).unwrap();
    println!("call at +{call:#x}, {} in its line", call % 16);
    assert!(call % 16 + 5 <= 16);
    // The vehicle cheats agree on the function they call.
    let at = |rva: usize, n: usize| {
        let s = head.sections.iter().find(|s| (s.rva..s.rva + s.file_size).contains(&rva)).expect("in the file");
        &file[s.file_at + rva - s.rva..][..n]
    };
    let table = found.sites.get(Site::CheatTable).unwrap();
    let targets: Vec<usize> = (0..places::CHEATS)
        .filter_map(|i| {
            let handler = u64::from_le_bytes(at(table + i * 8, 8).try_into().unwrap()).checked_sub(0x1_4000_0000)? as usize;
            game::spawn_target(at(handler, 19).try_into().unwrap(), handler)
        })
        .collect();
    println!("spawn: {} cheats call +{:#x}", targets.len(), targets[0]);
    // The spawned vehicle is read through the game's own code.
    let closest = found.natives.find(natives::GET_CLOSEST_VEHICLE).unwrap() as usize;
    let spawned = game::spawned_places(|rva, n| Some(at(rva, n).to_vec()), targets[0], closest).expect("the spawned vehicle's places");
    println!("spawned: {spawned:x?}");
    assert!([spawned.id, spawned.entity_of, spawned.reference_of].iter().all(|a| *a < head.size as usize));
    assert!(targets.len() >= 2 && targets.iter().all(|t| *t == targets[0]));
}

/// The game's file laid out in memory as an engine lays it (none of it is run): the menu recognises it there, takes its
/// place by changing the distance of one call, and changes nothing else.
#[test]
fn the_menu_takes_its_place_in_the_image_and_changes_nothing_else() {
    use windows_sys::Win32::System::Memory::{VirtualAlloc, MEM_COMMIT, MEM_RESERVE, PAGE_EXECUTE_READWRITE};
    let Some(path) = std::env::var_os("CTA_GAME_EXE") else { return println!("SKIP: CTA_GAME_EXE is not set") };
    let file = std::fs::read(path).unwrap();
    let head = Head::parse(&file).unwrap();
    let base = unsafe { VirtualAlloc(0x1_4000_0000 as *const _, head.size as usize, MEM_COMMIT | MEM_RESERVE, PAGE_EXECUTE_READWRITE) } as *mut u8;
    assert_eq!(base as usize, 0x1_4000_0000);
    let image = unsafe { std::slice::from_raw_parts_mut(base, head.size as usize) };
    image[..0x1000].copy_from_slice(&file[..0x1000]);
    for s in &head.sections {
        let n = s.size.min(s.file_size);
        image[s.rva..s.rva + n].copy_from_slice(&file[s.file_at..s.file_at + n]);
    }
    let before = image.to_vec();
    cta_trainer::settle(&|line: &str| println!("{line}")).unwrap();
    let changed: Vec<usize> = (0..before.len()).filter(|i| before[*i] != image[*i]).collect();
    println!("changed: {changed:x?}");
    let game = game::GAME.get().unwrap();
    let call = game.sites.get(Site::HookCall).unwrap();
    let check = game.sites.get(Site::ControlRead).unwrap();
    assert!(!changed.is_empty() && changed.iter().all(|at| (call + 1..call + 5).contains(at) || (check..check + 5).contains(at)), "{changed:x?}");
    // The game's control check begins with a jump to our page, which ends by going back after what was there.
    assert_eq!((image[check], &before[check..check + 7]), (0xE9, &places::CONTROL_READ_BEGINS[..]));
    let page = (base as usize + check + 5).wrapping_add_signed(i32::from_le_bytes(image[check + 1..check + 5].try_into().unwrap()) as isize);
    let stub = unsafe { std::slice::from_raw_parts(page as *const u8, 56) };
    assert_eq!(stub, &cta_trainer::hook::control_stub(&places::CONTROL_READ_BEGINS, game::BLOCKED.as_ptr() as usize, base as usize + check + 7)[..]);
    // The page it names jumps to our turn, and what it named before is kept.
    let at = base as usize + call;
    let ours = cta_trainer::hook::target(at, image[call..call + 5].try_into().unwrap()).unwrap();
    let jump = unsafe { std::slice::from_raw_parts(ours as *const u8, 14) };
    assert_eq!((&jump[..6], u64::from_le_bytes(jump[6..].try_into().unwrap())), (&[0xFF, 0x25, 0, 0, 0, 0][..], game::frame_hook as *const () as u64));
    assert_eq!(Some(game.named), cta_trainer::hook::target(at, before[call..call + 5].try_into().unwrap()));
    assert!(game.spawn_function().is_ok());
}
