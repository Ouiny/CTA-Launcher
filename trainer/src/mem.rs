//! Reading the game's memory without ever faulting on it, and knowing its image.

use std::ffi::c_void;

use windows_sys::Win32::System::Diagnostics::Debug::{ReadProcessMemory, WriteProcessMemory};
use windows_sys::Win32::System::Memory::{VirtualQuery, MEMORY_BASIC_INFORMATION};
use windows_sys::Win32::System::Threading::GetCurrentProcess;

/// The build this menu knows, `game_scarlett_master.exe` 1.0.2.1: as our `succes` plugin checks it.
pub const IMAGE_SIZE: u32 = 0x0b06_d000;
pub const IMAGE_TIME: u32 = 0x6af7_83d4;
const PREFERRED: usize = 0x1_4000_0000;
const EXECUTE: u32 = 0x2000_0000;

/// Reads into `to`; false when all of it cannot be read.
pub fn read_into(at: usize, to: &mut [u8]) -> bool {
    let mut got = 0;
    // SAFETY: the system copies what it can read of `at` into `to`, and says so.
    let ok = unsafe { ReadProcessMemory(GetCurrentProcess(), at as *const c_void, to.as_mut_ptr().cast(), to.len(), &mut got) };
    ok != 0 && got == to.len()
}

pub fn read<const N: usize>(at: usize) -> Option<[u8; N]> {
    let mut b = [0; N];
    (at >= 0x1_0000 && read_into(at, &mut b)).then_some(b)
}

pub fn read_u32(at: usize) -> Option<u32> {
    read(at).map(u32::from_le_bytes)
}

pub fn read_u64(at: usize) -> Option<u64> {
    read(at).map(u64::from_le_bytes)
}

/// Three floats that can be a place or a direction.
pub fn read_vector(at: usize) -> Option<[f32; 3]> {
    let b: [u8; 12] = read(at)?;
    let v: [f32; 3] = std::array::from_fn(|i| f32::from_le_bytes(b[i * 4..i * 4 + 4].try_into().unwrap()));
    v.iter().all(|c| c.is_finite() && c.abs() < 1.0e6).then_some(v)
}

/// Writes data of the game (never its code).
pub fn write(at: usize, what: &[u8]) -> bool {
    let mut put = 0;
    // SAFETY: the system writes `what` at `at` if it can, and says so.
    unsafe { WriteProcessMemory(GetCurrentProcess(), at as *const c_void, what.as_ptr().cast(), what.len(), &mut put) != 0 && put == what.len() }
}

/// The parts of an image's header that are used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Head {
    pub time: u32,
    pub size: u32,
    pub sections: Vec<Section>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Section {
    pub name: [u8; 8],
    pub rva: usize,
    pub size: usize,
    pub file_at: usize,
    pub file_size: usize,
    pub code: bool,
}

impl Head {
    pub fn parse(b: &[u8]) -> Option<Head> {
        let word = |at: usize| Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?));
        let half = |at: usize| word(at).map(|w| (w & 0xFFFF) as usize);
        if b.get(..2)? != b"MZ" {
            return None;
        }
        let pe = word(0x3C)? as usize;
        if b.get(pe..pe.checked_add(6)?)? != b"PE\0\0\x64\x86" {
            return None;
        }
        let table = pe + 24 + half(pe + 20)?;
        let sections = (0..half(pe + 6)?)
            .map(|n| {
                let at = table + n * 40;
                Some(Section {
                    name: b.get(at..at + 8)?.try_into().ok()?,
                    size: word(at + 8)? as usize,
                    rva: word(at + 12)? as usize,
                    file_size: word(at + 16)? as usize,
                    file_at: word(at + 20)? as usize,
                    code: word(at + 36)? & EXECUTE != 0,
                })
            })
            .collect::<Option<Vec<_>>>()?;
        Some(Head { time: word(pe + 8)?, size: word(pe + 24 + 56)?, sections })
    }

    pub fn known(&self) -> bool {
        (self.time, self.size) == (IMAGE_TIME, IMAGE_SIZE)
    }
}

pub fn head_at(base: usize) -> Option<Head> {
    let mut b = [0; 0x1000];
    (base >= 0x1_0000 && read_into(base, &mut b)).then(|| Head::parse(&b)).flatten()
}

/// Where the known build is mapped, if it is.
pub fn find_game() -> Option<(usize, Head)> {
    let known = |base: usize| head_at(base).filter(Head::known).map(|h| (base, h));
    if let Some(found) = known(PREFERRED) {
        return Some(found);
    }
    let mut at = 0x1_0000usize;
    let (mut last, size) = (0, std::mem::size_of::<MEMORY_BASIC_INFORMATION>());
    // SAFETY: the query only fills the structure it is given.
    while at < 0x7fff_ffff_0000 {
        let mut r: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
        if unsafe { VirtualQuery(at as *const c_void, &mut r, size) } == 0 || r.RegionSize == 0 {
            return None;
        }
        let allocation = r.AllocationBase as usize;
        if allocation != 0 && allocation != last {
            last = allocation;
            if let Some(found) = known(allocation) {
                return Some(found);
            }
        }
        at = r.BaseAddress as usize + r.RegionSize;
    }
    None
}

/// A copy of a section as it is now; what cannot be read is zeros.
pub fn copy_of(base: usize, s: &Section) -> Vec<u8> {
    const STEP: usize = 0x1_0000;
    let mut b = vec![0; s.size];
    for (i, part) in b.chunks_mut(STEP).enumerate() {
        if !read_into(base + s.rva + i * STEP, part) {
            part.fill(0);
        }
    }
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_cannot_be_read_is_said_and_never_faults() {
        let here = 0x1122_3344_5566_7788u64;
        assert_eq!(read_u64(&raw const here as usize), Some(here));
        assert_eq!((read_u64(0), read_u64(0x1_0000), read_u32(usize::MAX - 8)), (None, None, None));
        let v = [1.0f32, f32::NAN, 0.0];
        assert_eq!(read_vector(v.as_ptr() as usize), None);
        assert!(!write(8, &[1]));
    }

    /// This very program is a mapped image, and not the game.
    #[test]
    fn a_program_that_is_not_the_game_is_not_taken_for_it() {
        let ours = unsafe { windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(std::ptr::null()) } as usize;
        let head = head_at(ours).unwrap();
        assert!(!head.known() && head.sections.iter().any(|s| s.code));
        assert!(find_game().is_none());
        let same = Head { time: IMAGE_TIME, size: IMAGE_SIZE, sections: vec![] };
        assert!(same.known() && !Head { time: IMAGE_TIME + 1, ..same.clone() }.known() && !Head { size: 1, ..same }.known());
        assert_eq!((Head::parse(b"MZ"), Head::parse(&[0; 4096])), (None, None));
    }
}
