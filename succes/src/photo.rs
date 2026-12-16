//! The game's own photos, read from the frames the engine shows.
//!
//! The game hides its interface for the frame it wants kept, asks the
//! console for a screenshot, and shows the interface again. Our Larp build
//! keeps the next frame it presents; an engine we did not build keeps none.
//! From inside its process the same frame can still be read: every frame it
//! shows goes through Windows' `Present`, which is ours first here. After a
//! request, the frames presented are copied back from the graphics card
//! (a copy of the back buffer, on a queue of ours: the engine's is never
//! waited on, nor is `Present` held; the frame copied is the one presented
//! just before, whose drawing is over, and its bytes are read at a later
//! `Present`, once the card has copied them) and written as BMP
//! files in the folder `CTA_PHOTO_DIR` names.
//!
//! Which frame: seen in a real game (2026-12-16, 24 frames of two requests),
//! the interface fades out over the first frame or two after the request,
//! the picture stays clean for three of the game's frames, then the screen
//! goes black (the shutter) and the interface comes back. The frame kept is
//! the one two before the screen goes black: counted in frames of the game
//! or in milliseconds it would be another one at another frame rate, or with
//! frames made in between. It is written whole as `.photo_<n>.bmp`, and said
//! in the log (`photo: saved`), where the launcher looks for it.

use std::ffi::c_void;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, AtomicU64, AtomicUsize, Ordering};

use windows::core::{w, Interface, HRESULT};
use windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_11_0;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, WINDOW_EX_STYLE, WS_OVERLAPPED};

use crate::said;

/// The frames kept after a request.
const FRAMES: u32 = 90;
/// For how long after it (milliseconds).
const WITHIN: u64 = 600;

type Present = unsafe extern "system" fn(*mut c_void, u32, u32) -> HRESULT;
type Present1 = unsafe extern "system" fn(*mut c_void, u32, u32, *const c_void) -> HRESULT;

/// Windows' own two, once ours are in their place.
static PRESENT: AtomicUsize = AtomicUsize::new(0);
static PRESENT1: AtomicUsize = AtomicUsize::new(0);
/// The frames still to keep, the request they are of and when it came (milliseconds).
static LEFT: AtomicU32 = AtomicU32::new(0);
static REQUEST: AtomicU32 = AtomicU32::new(0);
static ASKED: AtomicU64 = AtomicU64::new(0);
static SEEN: AtomicU32 = AtomicU32::new(0);

fn clock() -> u64 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed().as_millis() as u64
}

/// The game asks for a photo: the next frames presented are kept.
pub fn ask() {
    if PRESENT.load(Ordering::SeqCst) != 0 {
        ASKED.store(clock(), Ordering::SeqCst);
        REQUEST.fetch_add(1, Ordering::SeqCst);
        LEFT.store(FRAMES, Ordering::SeqCst);
    }
}

/// Puts ours in the place of `Present` and `Present1` in the method table
/// every swap chain of the process shares: read from a swap chain made here
/// for that, on a window never shown, and released at once.
pub unsafe fn hook() -> Result<(), String> {
    clock();
    let window = CreateWindowExW(WINDOW_EX_STYLE(0), w!("STATIC"), w!(""), WS_OVERLAPPED, 0, 0, 64, 64, None, None, None, None).map_err(|e| format!("window: {e}"))?;
    let table = (|| -> windows::core::Result<usize> {
        let factory: IDXGIFactory2 = CreateDXGIFactory1()?;
        let mut device: Option<ID3D12Device> = None;
        D3D12CreateDevice(None, D3D_FEATURE_LEVEL_11_0, &mut device)?;
        let device = device.ok_or_else(windows::core::Error::empty)?;
        let queue: ID3D12CommandQueue = device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC::default())?;
        let desc = DXGI_SWAP_CHAIN_DESC1 {
            Width: 64,
            Height: 64,
            Format: DXGI_FORMAT_R8G8B8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 2,
            SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
            ..Default::default()
        };
        let chain = factory.CreateSwapChainForHwnd(&queue, window, &desc, None, None)?;
        Ok(*(chain.as_raw() as *const usize))
    })();
    let _ = DestroyWindow(window);
    let table = table.map_err(|e| format!("swap chain: {e}"))?;
    // `Present` and `Present1`, by their rank in the table.
    let (at, at1) = (table + 8 * 8, table + 22 * 8);
    let (was, was1) = (*(at as *const usize), *(at1 as *const usize));
    if was == 0 || was1 == 0 || was == on_present as *const () as usize {
        return Err("method table not as expected".into());
    }
    PRESENT.store(was, Ordering::SeqCst);
    PRESENT1.store(was1, Ordering::SeqCst);
    let (ours, ours1) = (on_present as *const () as usize, on_present1 as *const () as usize);
    if !crate::write(at, &ours.to_le_bytes(), crate::READ_WRITE) || !crate::write(at1, &ours1.to_le_bytes(), crate::READ_WRITE) {
        return Err("method table not writable".into());
    }
    said("the frames shown can be read: the game's photos are kept from them");
    Ok(())
}

unsafe extern "system" fn on_present(this: *mut c_void, sync: u32, flags: u32) -> HRESULT {
    seen(this, flags);
    std::mem::transmute::<usize, Present>(PRESENT.load(Ordering::SeqCst))(this, sync, flags)
}

unsafe extern "system" fn on_present1(this: *mut c_void, sync: u32, flags: u32, more: *const c_void) -> HRESULT {
    seen(this, flags);
    std::mem::transmute::<usize, Present1>(PRESENT1.load(Ordering::SeqCst))(this, sync, flags, more)
}

/// A copy asked of the graphics card and not yet read.
#[derive(Clone)]
struct Copy {
    back: ID3D12Resource,
    fence: ID3D12Fence,
    place: D3D12_PLACED_SUBRESOURCE_FOOTPRINT,
    format: DXGI_FORMAT,
    request: u32,
    rank: u32,
    after: u64,
    /// Kept until the card is done with them.
    _work: (ID3D12CommandAllocator, ID3D12GraphicsCommandList),
}

// SAFETY: Direct3D 12's interfaces may be used from any thread.
unsafe impl Send for Copy {}

/// What is known of the request in hand, from its frames read so far.
struct Choice {
    request: u32,
    /// The lightest frame's light, the two last frames that were not black,
    /// the first one a tenth of a second after the request, and whether a
    /// picture was written.
    light: u64,
    recent: Vec<Copy>,
    later: Option<Copy>,
    done: bool,
}

/// What is ours on the engine's device: a queue, and the copies under way.
struct Ours {
    device: usize,
    queue: Option<ID3D12CommandQueue>,
    copies: Vec<Copy>,
    choice: Choice,
    /// The swap chain and the buffer it presented last.
    last: (usize, u32),
}

// SAFETY: Direct3D 12's interfaces may be used from any thread; all of it is behind the one lock.
unsafe impl Send for Ours {}

static OURS: std::sync::Mutex<Ours> = std::sync::Mutex::new(Ours { device: 0, queue: None, copies: Vec::new(), choice: Choice { request: 0, light: 0, recent: Vec::new(), later: None, done: true }, last: (0, 0) });

/// A frame is about to be shown: the copies the card has finished are
/// written, and the frame shown just before is copied when one is waited for.
unsafe fn seen(this: *mut c_void, flags: u32) {
    const TEST: u32 = 1;
    if SEEN.fetch_add(1, Ordering::Relaxed) == 0 {
        said("a first frame went through here");
    }
    if flags & TEST != 0 {
        return;
    }
    let Ok(mut ours) = OURS.try_lock() else { return };
    let before = ours.last;
    if let Some(chain) = IDXGISwapChain::from_raw_borrowed(&this).and_then(|c| c.cast::<IDXGISwapChain3>().ok()) {
        ours.last = (this as usize, chain.GetCurrentBackBufferIndex());
    }
    let mut done = Vec::new();
    let mut i = 0;
    while i < ours.copies.len() {
        if ours.copies[i].fence.GetCompletedValue() >= 1 {
            done.push(ours.copies.remove(i));
        } else {
            i += 1;
        }
    }
    for copy in done {
        if weigh(&mut ours.choice, copy) {
            LEFT.store(0, Ordering::SeqCst);
        }
    }
    // No black screen came in time: the frame of a tenth of a second after the request, or the last one.
    if LEFT.load(Ordering::SeqCst) == 0 && ours.copies.is_empty() && !ours.choice.done {
        ours.choice.done = true;
        let all = std::mem::take(&mut ours.choice.recent);
        match ours.choice.later.take().or_else(|| all.into_iter().last()) {
            Some(copy) => write_aside(copy, "no black screen seen after it"),
            None => said(&format!("photo {}: no frame read", ours.choice.request)),
        }
    }
    let left = LEFT.load(Ordering::SeqCst);
    if left == 0 || LEFT.compare_exchange(left, left - 1, Ordering::SeqCst, Ordering::SeqCst).is_err() {
        return;
    }
    let (rank, after) = (FRAMES - left + 1, clock().saturating_sub(ASKED.load(Ordering::SeqCst)));
    if after > WITHIN || before.0 != this as usize {
        if after > WITHIN {
            LEFT.store(0, Ordering::SeqCst);
        }
        return;
    }
    if let Err(e) = copy(&mut ours, this, before.1, rank, after) {
        // What cannot be copied once is not tried again for this request.
        LEFT.store(0, Ordering::SeqCst);
        said(&format!("photo {}: frame {rank} not copied: {e}", REQUEST.load(Ordering::SeqCst)));
    }
}

/// Where the pictures go.
fn dir() -> Option<PathBuf> {
    std::env::var_os("CTA_PHOTO_DIR").filter(|v| !v.is_empty()).map(PathBuf::from)
}

/// Asks the graphics card for a copy of the swap chain's buffer `index`
/// (the frame on screen: its drawing is over), on a queue of ours.
unsafe fn copy(ours: &mut Ours, this: *mut c_void, index: u32, rank: u32, after: u64) -> Result<(), String> {
    let e = |what: &'static str| move |e: windows::core::Error| format!("{what}: {e}");
    let chain = IDXGISwapChain::from_raw_borrowed(&this).ok_or("no swap chain")?;
    let frame: ID3D12Resource = chain.GetBuffer(index).map_err(e("back buffer"))?;
    let mut device: Option<ID3D12Device> = None;
    frame.GetDevice(&mut device).map_err(e("device"))?;
    let device = device.ok_or("no device")?;
    if ours.device != device.as_raw() as usize || ours.queue.is_none() {
        ours.copies.clear();
        ours.queue = Some(device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC::default()).map_err(e("queue"))?);
        ours.device = device.as_raw() as usize;
    }
    let queue = ours.queue.as_ref().ok_or("no queue")?;
    let desc = frame.GetDesc();
    let (mut place, mut total) = (D3D12_PLACED_SUBRESOURCE_FOOTPRINT::default(), 0u64);
    device.GetCopyableFootprints(&desc, 0, 1, 0, Some(&mut place), None, None, Some(&mut total));
    let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_READBACK, ..Default::default() };
    let buffer = D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
        Width: total,
        Height: 1,
        DepthOrArraySize: 1,
        MipLevels: 1,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
        ..Default::default()
    };
    let mut back: Option<ID3D12Resource> = None;
    device.CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &buffer, D3D12_RESOURCE_STATE_COPY_DEST, None, &mut back).map_err(e("read-back buffer"))?;
    let back = back.ok_or("no read-back buffer")?;
    let allocator: ID3D12CommandAllocator = device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT).map_err(e("allocator"))?;
    let list: ID3D12GraphicsCommandList = device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &allocator, None).map_err(e("list"))?;
    // The interface pointers lent to the two structures are not counted: both resources outlive the call.
    // A presented buffer is in the common state: a copy may read it as it is, on any queue.
    let from = D3D12_TEXTURE_COPY_LOCATION { pResource: std::mem::transmute_copy(&frame), Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX, Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 } };
    let into = D3D12_TEXTURE_COPY_LOCATION { pResource: std::mem::transmute_copy(&back), Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT, Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { PlacedFootprint: place } };
    list.CopyTextureRegion(&into, 0, 0, 0, &from, None);
    list.Close().map_err(e("list closed"))?;
    queue.ExecuteCommandLists(&[Some(list.cast::<ID3D12CommandList>().map_err(e("list"))?)]);
    let fence: ID3D12Fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE).map_err(e("fence"))?;
    queue.Signal(&fence, 1).map_err(e("signal"))?;
    ours.copies.push(Copy { back, fence, place, format: desc.Format, request: REQUEST.load(Ordering::SeqCst), rank, after, _work: (allocator, list) });
    Ok(())
}

/// A frame of the request was read: whether the picture is chosen with it
/// (the screen went black: the frame two before is the one).
unsafe fn weigh(choice: &mut Choice, copy: Copy) -> bool {
    if copy.request != choice.request {
        *choice = Choice { request: copy.request, light: 0, recent: Vec::new(), later: None, done: false };
    }
    if choice.done {
        return true;
    }
    let Some(light) = light(&copy) else {
        choice.done = true;
        said(&format!("photo {}: frames of format {} are not read", copy.request, copy.format.0));
        return true;
    };
    choice.light = choice.light.max(light);
    if dark(light, choice.light) && !choice.recent.is_empty() {
        choice.done = true;
        choice.later = None;
        let kept = choice.recent.remove(0);
        choice.recent.clear();
        write_aside(kept, &format!("the screen went black at frame {}, {} ms", copy.rank, copy.after));
        return true;
    }
    if choice.later.is_none() && copy.after >= 100 {
        choice.later = Some(copy.clone());
    }
    choice.recent.push(copy);
    if choice.recent.len() > 2 {
        choice.recent.remove(0);
    }
    false
}

/// Whether a frame of that light is the black screen, the lightest frame of
/// the request being of light `most`.
pub fn dark(light: u64, most: u64) -> bool {
    most > 0 && light * 100 < most * 35
}

/// How light a frame is: the mean of one pixel in sixteen each way, 0 to 255.
unsafe fn light(copy: &Copy) -> Option<u64> {
    let (rows, width, height, pitch) = map(copy)?;
    let light = picture(rows, width, height, pitch, copy.format, 16).map(|bmp| bmp[54..].iter().map(|b| *b as u64).sum::<u64>() / (bmp.len() as u64 - 54).max(1));
    copy.back.Unmap(0, None);
    light
}

/// The bytes of a copy the card has finished, with the frame's width, height and bytes a row.
unsafe fn map<'a>(copy: &Copy) -> Option<(&'a [u8], usize, usize, usize)> {
    let place = &copy.place;
    let (width, height, pitch) = (place.Footprint.Width as usize, place.Footprint.Height as usize, place.Footprint.RowPitch as usize);
    let mut data = std::ptr::null_mut();
    copy.back.Map(0, None, Some(&mut data)).ok()?;
    Some((std::slice::from_raw_parts((data as *const u8).add(place.Offset as usize), pitch * (height - 1) + width * 4), width, height, pitch))
}

/// Writes the frame chosen as the request's picture, whole, from a thread of
/// its own (some twenty megabytes): no frame waits for it.
fn write_aside(copy: Copy, why: &str) {
    let why = why.to_string();
    std::thread::spawn(move || {
        let what = format!("photo {}: frame {}, {} ms after the request ({why})", copy.request, copy.rank, copy.after);
        // SAFETY: the copy is finished and its buffer is ours alone.
        match unsafe { written(&copy) } {
            // The launcher looks for the words `photo: saved`.
            Ok(name) => said(&format!("photo: saved {name}; {what}")),
            Err(e) => said(&format!("{what}, not kept: {e}")),
        }
    });
}

/// Writes a copy the card has finished: under another name first, so that
/// nobody reads half a file. The file's name.
unsafe fn written(copy: &Copy) -> Result<String, String> {
    let to = dir().ok_or("no folder named (CTA_PHOTO_DIR)")?;
    let (rows, width, height, pitch) = map(copy).ok_or("the copy cannot be read")?;
    let bmp = picture(rows, width, height, pitch, copy.format, 1);
    copy.back.Unmap(0, None);
    let bmp = bmp.ok_or_else(|| format!("{width}x{height}, format {} not read", copy.format.0))?;
    std::fs::create_dir_all(&to).map_err(|e| e.to_string())?;
    let name = format!(".photo_{}.bmp", copy.request);
    let new = to.join(format!("{name}.new"));
    std::fs::write(&new, bmp).and_then(|()| std::fs::rename(&new, to.join(&name))).map_err(|e| e.to_string())?;
    Ok(format!("{name} ({width}x{height}, format {})", copy.format.0))
}

/// A 24-bit BMP file of the frame's rows (four bytes a pixel, `pitch` bytes a
/// row), one pixel in `step` each way. `None` for a format not known here.
pub fn picture(rows: &[u8], width: usize, height: usize, pitch: usize, format: DXGI_FORMAT, step: usize) -> Option<Vec<u8>> {
    // Red, green and blue of a pixel's four bytes.
    let rgb: fn(&[u8]) -> [u8; 3] = match format {
        DXGI_FORMAT_R8G8B8A8_UNORM | DXGI_FORMAT_R8G8B8A8_UNORM_SRGB => |p| [p[0], p[1], p[2]],
        DXGI_FORMAT_B8G8R8A8_UNORM | DXGI_FORMAT_B8G8R8A8_UNORM_SRGB | DXGI_FORMAT_B8G8R8X8_UNORM => |p| [p[2], p[1], p[0]],
        DXGI_FORMAT_R10G10B10A2_UNORM => |p| {
            let v = u32::from_le_bytes([p[0], p[1], p[2], p[3]]);
            [(v >> 2) as u8, (v >> 12) as u8, (v >> 22) as u8]
        },
        _ => return None,
    };
    let (w, h) = (width / step, height / step);
    let row = (w * 3 + 3) & !3;
    let mut file = vec![0u8; 54 + row * h];
    file[0..2].copy_from_slice(b"BM");
    let len = file.len() as u32;
    file[2..6].copy_from_slice(&len.to_le_bytes());
    file[10..14].copy_from_slice(&54u32.to_le_bytes());
    file[14..18].copy_from_slice(&40u32.to_le_bytes());
    file[18..22].copy_from_slice(&(w as i32).to_le_bytes());
    file[22..26].copy_from_slice(&(h as i32).to_le_bytes());
    file[26..28].copy_from_slice(&1u16.to_le_bytes());
    file[28..30].copy_from_slice(&24u16.to_le_bytes());
    file[34..38].copy_from_slice(&((row * h) as u32).to_le_bytes());
    for y in 0..h {
        // A BMP's rows go from the bottom up.
        let out = 54 + (h - 1 - y) * row;
        for x in 0..w {
            let at = y * step * pitch + x * step * 4;
            let [r, g, b] = rgb(&rows[at..at + 4]);
            file[out + x * 3..out + x * 3 + 3].copy_from_slice(&[b, g, r]);
        }
    }
    Some(file)
}

#[test]
fn a_frame_is_written_as_a_bmp_whatever_its_format() {
    // Two pixels by two, eight bytes of padding a row: red, green / blue, white.
    let rgba: Vec<u8> = [[255, 0, 0, 255, 0, 255, 0, 255], [0, 0, 255, 255, 255, 255, 255, 255]].iter().flat_map(|r| r.iter().copied().chain([9; 8])).collect();
    let bmp = picture(&rgba[..16 + 8], 2, 2, 16, DXGI_FORMAT_R8G8B8A8_UNORM, 1).unwrap();
    assert_eq!((&bmp[..2], bmp.len(), bmp[18], bmp[22]), (&b"BM"[..], 54 + 16, 2, 2));
    // Bottom row first, blue-green-red: blue, white (and two bytes of padding), then red, green.
    assert_eq!(&bmp[54..], &[255, 0, 0, 255, 255, 255, 0, 0, 0, 0, 255, 0, 255, 0, 0, 0]);
    // The same picture with blue first, and with ten bits a colour.
    let bgra: Vec<u8> = rgba.chunks(4).flat_map(|p| [p[2], p[1], p[0], p[3]]).collect();
    assert_eq!(picture(&bgra[..24], 2, 2, 16, DXGI_FORMAT_B8G8R8A8_UNORM, 1).unwrap(), bmp);
    let ten: Vec<u8> = rgba.chunks(4).flat_map(|p| (((p[0] as u32) << 2 | (p[0] as u32) >> 6) | ((p[1] as u32) << 2 | (p[1] as u32) >> 6) << 10 | ((p[2] as u32) << 2 | (p[2] as u32) >> 6) << 20).to_le_bytes()).collect();
    assert_eq!(picture(&ten[..24], 2, 2, 16, DXGI_FORMAT_R10G10B10A2_UNORM, 1).unwrap(), bmp);
    // One pixel in two each way; a format not known.
    assert_eq!(picture(&rgba[..24], 2, 2, 16, DXGI_FORMAT_R8G8B8A8_UNORM, 2).unwrap()[54..57], [0, 0, 255]);
    assert!(picture(&rgba[..24], 2, 2, 16, DXGI_FORMAT_R16G16B16A16_FLOAT, 1).is_none());
    // The black screen: far darker than the lightest frame seen; a dark scene's own frames are not.
    assert!(dark(8, 90) && dark(30, 90) && !dark(40, 90) && !dark(90, 90) && !dark(0, 0) && !dark(5, 6));
}

/// On this PC's graphics card, with a window never shown: a swap chain like
/// an engine's, ours in the place of its `Present`, a request, and the
/// frames it presents are found as files. `cargo test -- --ignored`.
#[test]
#[ignore]
fn frames_presented_after_a_request_are_kept() {
    let dir = std::env::temp_dir().join(format!("cta-photo-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::env::set_var("CTA_PHOTO_DIR", &dir);
    std::env::set_var("CTA_ACHIEVEMENTS_FILE", dir.join("achievements.txt"));
    unsafe {
        let window = CreateWindowExW(WINDOW_EX_STYLE(0), w!("STATIC"), w!(""), WS_OVERLAPPED, 0, 0, 640, 360, None, None, None, None).unwrap();
        let factory: IDXGIFactory2 = CreateDXGIFactory1().unwrap();
        let mut device: Option<ID3D12Device> = None;
        D3D12CreateDevice(None, D3D_FEATURE_LEVEL_11_0, &mut device).unwrap();
        let device = device.unwrap();
        let queue: ID3D12CommandQueue = device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC::default()).unwrap();
        let desc = DXGI_SWAP_CHAIN_DESC1 { Width: 640, Height: 360, Format: DXGI_FORMAT_R10G10B10A2_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT, BufferCount: 3, SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD, ..Default::default() };
        let chain = factory.CreateSwapChainForHwnd(&queue, window, &desc, None, None).unwrap();
        hook().unwrap();
        // Nothing asked: nothing kept.
        chain.Present(0, DXGI_PRESENT(0)).ok().unwrap();
        assert!(!dir.join(".photo_1.bmp").exists());
        ask();
        // A frame every hundredth of a second, until the window after the request is over and its copies read.
        for _ in 0..80 {
            std::thread::sleep(std::time::Duration::from_millis(10));
            chain.Present(0, DXGI_PRESENT(0)).ok().unwrap();
        }
        let _ = DestroyWindow(window);
    }
    println!("{}", std::fs::read_to_string(dir.join("achievements-plugin.log")).unwrap_or_default());
    // The window's frames are all alike (nothing is drawn): no black screen, the frame of a tenth of a second
    // after the request is the picture, whole, once the window is over.
    std::thread::sleep(std::time::Duration::from_millis(300));
    let log = std::fs::read_to_string(dir.join("achievements-plugin.log")).unwrap_or_default();
    println!("{log}");
    assert!(log.contains("photo: saved .photo_1.bmp (640x360, format 24)") && log.contains("no black screen seen"), "{log}");
    assert_eq!(std::fs::metadata(dir.join(".photo_1.bmp")).unwrap().len(), 54 + 640 * 3 * 360);
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 2);
    let _ = std::fs::remove_dir_all(&dir);
}
