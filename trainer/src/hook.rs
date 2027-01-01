//! Our turn in each of the game's updates: one `call` of its code names us instead, and we call what it named.
//!
//! The place is the one Mandy 2.2.6 uses (`Site::HookCall`), and the change is made as its `call_site_live` does
//! (`crates/leonida-loader/src/detour.rs`, GPL-3.0-or-later): in one 16-byte exchange, for the game may be running
//! that very code. The call is read as it stands: if the engine or another menu was there first, it keeps its turn.

use std::ffi::c_void;

use windows_sys::Win32::System::Diagnostics::Debug::FlushInstructionCache;
use windows_sys::Win32::System::Memory::{
    VirtualAlloc, VirtualProtect, MEM_COMMIT, MEM_RESERVE, PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE, PAGE_READWRITE,
};
use windows_sys::Win32::System::Threading::GetCurrentProcess;

use crate::mem;

/// What a call at `at` (its five bytes) names.
pub fn target(at: usize, call: [u8; 5]) -> Option<usize> {
    let rel = i32::from_le_bytes(call[1..].try_into().unwrap());
    (call[0] == 0xE8).then(|| (at + 5).wrapping_add_signed(rel as isize))
}

/// The five bytes of a call at `at` of `to`, if it is in reach.
fn call_of(at: usize, to: usize) -> Option<[u8; 5]> {
    let [a, b, c, d] = i32::try_from(to as i64 - (at + 5) as i64).ok()?.to_le_bytes();
    Some([0xE8, a, b, c, d])
}

/// A page of ours within reach of `at` that jumps to `hook`. Never freed.
fn stub(at: usize, hook: usize) -> Result<usize, String> {
    // jmp [rip + 0]; the address.
    let mut code = [0u8; 14];
    code[..2].copy_from_slice(&[0xFF, 0x25]);
    code[6..].copy_from_slice(&(hook as u64).to_le_bytes());
    page(at, &code)
}

/// What the game's control check is sent through: while the byte at `blocked` is not 0 every control is taken as
/// held off for this update (`edx` = 1 where the game reads the control's own byte), as the game does itself in a
/// cutscene; then the check goes on at `back`, after the two instructions (`was`) that were at its beginning.
pub fn control_stub(was: &[u8; 7], blocked: usize, back: usize) -> [u8; 56] {
    let mut c = [0u8; 56];
    c[..7].copy_from_slice(&[0x48, 0x8B, 0x05, 33, 0, 0, 0]); // mov rax, [rip+33]: the address at 40
    c[7..12].copy_from_slice(&[0x80, 0x38, 0x00, 0x75, 13]); // cmp byte [rax], 0; jne 25
    c[12..19].copy_from_slice(was);
    c[19..25].copy_from_slice(&[0xFF, 0x25, 23, 0, 0, 0]); // jmp [rip+23]: the address at 48
    c[25..30].copy_from_slice(&[0xBA, 1, 0, 0, 0]); // mov edx, 1
    c[30..33].copy_from_slice(&was[4..]); // mov eax, r8d
    c[33..39].copy_from_slice(&[0xFF, 0x25, 9, 0, 0, 0]); // jmp [rip+9]: the address at 48
    c[39] = 0xCC;
    c[40..48].copy_from_slice(&(blocked as u64).to_le_bytes());
    c[48..].copy_from_slice(&(back as u64).to_le_bytes());
    c
}

/// Sends the game's control check (`at`, which begins with `was`) through [`control_stub`].
///
/// # Safety
/// `at` is that check in the running game; `blocked` a byte that lives as long as the game.
pub unsafe fn detour(at: usize, was: &[u8; 7], blocked: usize) -> Result<(), String> {
    if at % 16 != 0 || !std::arch::is_x86_feature_detected!("cmpxchg16b") {
        return Err("the check cannot be changed at once while the game runs".into());
    }
    if mem::read::<7>(at).as_ref() != Some(was) {
        return Err("the check is not as it was (another mod is there already?)".into());
    }
    let to = page(at, &control_stub(was, blocked, at + 7))?;
    let [a, b, c, d] = i32::try_from(to as i64 - (at + 5) as i64).map_err(|_| "our page is too far")?.to_le_bytes();
    let before: [u8; 16] = mem::read(at).ok_or("the check cannot be read")?;
    let mut after = before;
    after[..5].copy_from_slice(&[0xE9, a, b, c, d]);
    let mut protect = 0;
    if VirtualProtect(at as *const c_void, 16, PAGE_EXECUTE_READWRITE, &mut protect) == 0 {
        return Err("the game's code cannot be written".into());
    }
    let done = exchange(at as *mut u128, u128::from_le_bytes(before), u128::from_le_bytes(after));
    let mut ours = 0;
    VirtualProtect(at as *const c_void, 16, protect, &mut ours);
    FlushInstructionCache(GetCurrentProcess(), at as *const c_void, 16);
    done.then_some(()).ok_or_else(|| "the check changed meanwhile".into())
}

/// A page of ours within reach of `at`, holding `code`. Never freed.
fn page(at: usize, code: &[u8]) -> Result<usize, String> {
    const GRANULE: usize = 0x1_0000;
    let here = at & !(GRANULE - 1);
    // One gigabyte each way, from the nearest.
    let page = (1..1usize << 14)
        .flat_map(|k| [here.checked_sub(k * GRANULE), here.checked_add(k * GRANULE)])
        .flatten()
        .filter(|hint| *hint >= GRANULE)
        // SAFETY: a new page at a free address, or none.
        .map(|hint| unsafe { VirtualAlloc(hint as *const c_void, 4096, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE) })
        .find(|p| !p.is_null())
        .ok_or("no free page near the game")?;
    let mut old = 0;
    // SAFETY: the page is ours, new, and larger than the code.
    unsafe {
        std::ptr::copy_nonoverlapping(code.as_ptr(), page.cast(), code.len());
        if VirtualProtect(page, 4096, PAGE_EXECUTE_READ, &mut old) == 0 {
            return Err("our page could not be made code".into());
        }
        FlushInstructionCache(GetCurrentProcess(), page, code.len());
    }
    Ok(page as usize)
}

#[target_feature(enable = "cmpxchg16b")]
unsafe fn exchange(line: *mut u128, old: u128, new: u128) -> bool {
    use std::sync::atomic::Ordering::SeqCst;
    std::arch::x86_64::cmpxchg16b(line, old, new, SeqCst, SeqCst) == old
}

/// Makes the call at `at` one of `hook`, if its bytes are still `was`. On an error nothing has changed.
///
/// # Safety
/// `at` is a call in mapped code; `hook` takes what it passes, from any thread, for as long as the program lives.
pub unsafe fn install(at: usize, was: [u8; 5], hook: usize) -> Result<(), String> {
    if at % 16 + 5 > 16 || !std::arch::is_x86_feature_detected!("cmpxchg16b") {
        return Err("the call cannot be changed at once while the game runs".into());
    }
    let new = call_of(at, stub(at, hook)?).ok_or("our page is too far")?;
    let line = at & !15;
    let before: [u8; 16] = mem::read(line).ok_or("the call cannot be read")?;
    let from = at - line;
    if before[from..from + 5] != was {
        return Err("the call changed meanwhile".into());
    }
    let mut after = before;
    after[from..from + 5].copy_from_slice(&new);
    let mut protect = 0;
    if VirtualProtect(line as *const c_void, 16, PAGE_EXECUTE_READWRITE, &mut protect) == 0 {
        return Err("the game's code cannot be written".into());
    }
    let done = exchange(line as *mut u128, u128::from_le_bytes(before), u128::from_le_bytes(after));
    let mut ours = 0;
    VirtualProtect(line as *const c_void, 16, protect, &mut ours);
    FlushInstructionCache(GetCurrentProcess(), line as *const c_void, 16);
    done.then_some(()).ok_or_else(|| "the call changed meanwhile".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A check made like the game's (its two first instructions, then it gives back what it read), sent through our
    /// page and run: it reads the control's own byte, and 1 for every control while ours is set.
    #[test]
    fn the_controls_are_held_off_only_while_asked() {
        use std::sync::atomic::AtomicU8;
        const WAS: [u8; 7] = [0x0F, 0xB6, 0x51, 0x46, 0x44, 0x89, 0xC0];
        static BLOCKED: AtomicU8 = AtomicU8::new(0);
        unsafe {
            let at = VirtualAlloc(std::ptr::null(), 4096, MEM_COMMIT | MEM_RESERVE, PAGE_EXECUTE_READWRITE) as *mut u8;
            // movzx edx, byte [rcx+46h]; mov eax, r8d; shl eax, 8; or eax, edx; ret
            let code = [&WAS[..], &[0xC1, 0xE0, 0x08, 0x09, 0xD0, 0xC3]].concat();
            std::ptr::copy_nonoverlapping(code.as_ptr(), at, code.len());
            let check: unsafe extern "win64" fn(*const u8, u32, u32) -> u32 = std::mem::transmute(at);
            let (free, held) = ([0u8; 0x50], { let mut v = [0u8; 0x50]; v[0x46] = 1; v });
            assert_eq!((check(free.as_ptr(), 0, 7), check(held.as_ptr(), 0, 7)), (0x700, 0x701));
            assert!(detour(at as usize, &[0; 7], BLOCKED.as_ptr() as usize).is_err(), "not the check: left alone");
            detour(at as usize, &WAS, BLOCKED.as_ptr() as usize).unwrap();
            assert_eq!((check(free.as_ptr(), 0, 7), check(held.as_ptr(), 0, 7)), (0x700, 0x701), "as before while not asked");
            BLOCKED.store(1, SeqCst);
            assert_eq!((check(free.as_ptr(), 0, 7), check(held.as_ptr(), 0, 9)), (0x701, 0x901));
            BLOCKED.store(0, SeqCst);
            assert_eq!(check(free.as_ptr(), 0, 7), 0x700);
        }
    }
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

    type Asked = unsafe extern "win64" fn(u64, u32, f32, u32) -> u8;
    static NAMED: AtomicUsize = AtomicUsize::new(0);
    static TURNS: AtomicUsize = AtomicUsize::new(0);

    extern "win64" fn ours(a: u64, b: u32, c: f32, d: u32) -> u8 {
        TURNS.fetch_add(1, SeqCst);
        let named: Asked = unsafe { std::mem::transmute(NAMED.load(SeqCst)) };
        unsafe { named(a, b, c, d) }
    }

    /// Code of ours, that can be run: at 0x40, `sub rsp, 28h; nop; nop; nop; nop; call +; add rsp, 28h; ret`; at 0x80, `lea eax, [rcx + rdx + 1]; ret`.
    fn made(nops: usize) -> usize {
        let page = unsafe { VirtualAlloc(std::ptr::null(), 4096, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE) };
        let mut code = vec![0xCCu8; 0x100];
        let mut f = vec![0x48, 0x83, 0xEC, 0x28];
        f.resize(4 + nops, 0x90);
        let at = 0x40 + f.len();
        f.extend(call_of(at, 0x80).unwrap());
        f.extend([0x48, 0x83, 0xC4, 0x28, 0xC3]);
        code[0x40..0x40 + f.len()].copy_from_slice(&f);
        code[0x80..0x85].copy_from_slice(&[0x8D, 0x44, 0x11, 0x01, 0xC3]);
        let mut old = 0;
        unsafe {
            std::ptr::copy_nonoverlapping(code.as_ptr(), page.cast(), code.len());
            VirtualProtect(page, 4096, PAGE_EXECUTE_READ, &mut old);
        }
        page as usize
    }

    #[test]
    fn the_call_is_ours_and_what_it_named_still_answers() {
        let page = made(4);
        let run: Asked = unsafe { std::mem::transmute(page + 0x40) };
        assert_eq!(unsafe { run(3, 4, 0.5, 9) }, 8);
        let at = page + 0x48;
        let was: [u8; 5] = mem::read(at).unwrap();
        NAMED.store(target(at, was).unwrap(), SeqCst);
        assert_eq!(NAMED.load(SeqCst), page + 0x80);
        // Run all along by another thread, as the game would be.
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let seen = stop.clone();
        let running = std::thread::spawn(move || {
            while !seen.load(SeqCst) {
                assert_eq!(unsafe { run(20, 21, 0.5, 0) }, 42);
            }
        });
        unsafe { install(at, was, ours as *const () as usize) }.unwrap();
        assert_eq!(unsafe { run(3, 4, 0.5, 9) }, 8);
        stop.store(true, SeqCst);
        running.join().unwrap();
        assert!(TURNS.load(SeqCst) >= 1);
        // A second change made for the old bytes is refused, and a call that is not one names nothing.
        assert!(unsafe { install(at, was, ours as *const () as usize) }.is_err());
        assert_eq!(target(at, [0xE9, 0, 0, 0, 0]), None);
    }

    #[test]
    fn a_call_across_two_lines_is_left_as_it_is() {
        let page = made(9);
        let at = page + 0x4D;
        let was: [u8; 5] = mem::read(at).unwrap();
        assert!(unsafe { install(at, was, ours as *const () as usize) }.is_err());
        assert_eq!(mem::read(at), Some(was));
    }
}
