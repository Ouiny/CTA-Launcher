//! The game's own photos, read from the frames the engine shows.
//!
//! The game hides its interface for the frame it wants kept, asks the
//! console for a screenshot, and shows the interface again. Our Larp build
//! keeps the next frame it presents; an engine we did not build keeps none.
//! From inside its process the same frame can still be read: every frame it
//! shows goes through Windows' `Present`, which is ours first here. After a
//! request, the frames presented are copied back from the graphics card
//! (a copy of the back buffer, on the queue the engine last sent work to, so
//! that the copy comes after the frame's drawing) and written as BMP
//! files in the folder `CTA_PHOTO_DIR` names.
//!
//! For now a trial: the frames of the six tenths of a second after a request
//! (twenty-four at most) are each kept, at a
//! quarter of their size, in `.essai-studio` there, named with their rank
//! and the milliseconds since the request, to see which of them the game
//! shows without its interface.

use std::ffi::c_void;
use std::mem::ManuallyDrop;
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
const FRAMES: u32 = 24;
/// For how long after it (milliseconds).
const WITHIN: u64 = 600;

type Present = unsafe extern "system" fn(*mut c_void, u32, u32) -> HRESULT;
type Present1 = unsafe extern "system" fn(*mut c_void, u32, u32, *const c_void) -> HRESULT;

type Execute = unsafe extern "system" fn(*mut c_void, u32, *const *mut c_void);

/// The queue work was last sent to: a swap chain does not say which queue it
/// presents with, and the frame's last drawing is sent just before it is
/// presented.
static QUEUE: AtomicUsize = AtomicUsize::new(0);
static EXECUTE: AtomicUsize = AtomicUsize::new(0);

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
    let tables = (|| -> windows::core::Result<(usize, usize)> {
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
        Ok((*(chain.as_raw() as *const usize), *(queue.as_raw() as *const usize)))
    })();
    let _ = DestroyWindow(window);
    let (table, queues) = tables.map_err(|e| format!("swap chain: {e}"))?;
    // `Present`, `Present1` and a queue's `ExecuteCommandLists`, by their rank in the tables.
    let (at, at1, at_x) = (table + 8 * 8, table + 22 * 8, queues + 10 * 8);
    let (was, was1, was_x) = (*(at as *const usize), *(at1 as *const usize), *(at_x as *const usize));
    if was == 0 || was1 == 0 || was_x == 0 || was == on_present as *const () as usize {
        return Err("method table not as expected".into());
    }
    PRESENT.store(was, Ordering::SeqCst);
    PRESENT1.store(was1, Ordering::SeqCst);
    EXECUTE.store(was_x, Ordering::SeqCst);
    let ours = [on_execute as *const () as usize, on_present as *const () as usize, on_present1 as *const () as usize];
    if [at_x, at, at1].iter().zip(ours).any(|(at, ours)| !crate::write(*at, &ours.to_le_bytes(), crate::READ_WRITE)) {
        return Err("method table not writable".into());
    }
    said("the frames shown can be read: the game's photos are kept from them");
    Ok(())
}

unsafe extern "system" fn on_execute(this: *mut c_void, count: u32, lists: *const *mut c_void) {
    QUEUE.store(this as usize, Ordering::Relaxed);
    std::mem::transmute::<usize, Execute>(EXECUTE.load(Ordering::SeqCst))(this, count, lists)
}

unsafe extern "system" fn on_present(this: *mut c_void, sync: u32, flags: u32) -> HRESULT {
    seen(this, flags);
    std::mem::transmute::<usize, Present>(PRESENT.load(Ordering::SeqCst))(this, sync, flags)
}

unsafe extern "system" fn on_present1(this: *mut c_void, sync: u32, flags: u32, more: *const c_void) -> HRESULT {
    seen(this, flags);
    std::mem::transmute::<usize, Present1>(PRESENT1.load(Ordering::SeqCst))(this, sync, flags, more)
}

/// A frame is about to be shown: kept when one is waited for.
unsafe fn seen(this: *mut c_void, flags: u32) {
    const TEST: u32 = 1;
    if SEEN.fetch_add(1, Ordering::Relaxed) == 0 {
        said("a first frame went through here");
    }
    let left = LEFT.load(Ordering::SeqCst);
    if flags & TEST != 0 || left == 0 || LEFT.compare_exchange(left, left - 1, Ordering::SeqCst, Ordering::SeqCst).is_err() {
        return;
    }
    let (rank, after) = (FRAMES - left + 1, clock().saturating_sub(ASKED.load(Ordering::SeqCst)));
    if after > WITHIN {
        LEFT.store(0, Ordering::SeqCst);
        return;
    }
    match keep(this, rank, after) {
        Ok(what) => said(&format!("photo {}: frame {rank}, {after} ms after the request, {what}", REQUEST.load(Ordering::SeqCst))),
        Err(e) => {
            // What cannot be read once is not tried again for this request.
            LEFT.store(0, Ordering::SeqCst);
            said(&format!("photo {}: frame {rank} not read: {e}", REQUEST.load(Ordering::SeqCst)));
        }
    }
}

/// Where the pictures go.
fn dir() -> Option<PathBuf> {
    std::env::var_os("CTA_PHOTO_DIR").filter(|v| !v.is_empty()).map(PathBuf::from)
}

/// Copies the frame about to be shown back from the graphics card and
/// writes it. What it was (size, format).
unsafe fn keep(this: *mut c_void, rank: u32, after: u64) -> Result<String, String> {
    let to = dir().ok_or("no folder named (CTA_PHOTO_DIR)")?.join(".essai-studio");
    let e = |what: &'static str| move |e: windows::core::Error| format!("{what}: {e}");
    let chain = IDXGISwapChain::from_raw_borrowed(&this).ok_or("no swap chain")?;
    let index = chain.cast::<IDXGISwapChain3>().map_err(e("swap chain 3"))?.GetCurrentBackBufferIndex();
    let frame: ID3D12Resource = chain.GetBuffer(index).map_err(e("back buffer"))?;
    let mut device: Option<ID3D12Device> = None;
    frame.GetDevice(&mut device).map_err(e("device"))?;
    let device = device.ok_or("no device")?;
    // The queue the frame's last drawing went to: a queue of this device, for drawing.
    let last = QUEUE.load(Ordering::Relaxed) as *mut c_void;
    let queue = ID3D12CommandQueue::from_raw_borrowed(&last).ok_or("no work was sent to a queue yet")?;
    let mut its: Option<ID3D12Device> = None;
    queue.GetDevice(&mut its).map_err(e("queue's device"))?;
    if queue.GetDesc().Type != D3D12_COMMAND_LIST_TYPE_DIRECT || its.as_ref().map(Interface::as_raw) != Some(device.as_raw()) {
        return Err("the last queue is not the frame's".into());
    }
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
    // The interface pointers lent to the structures below are not counted: they are ours until the end.
    let turn = |before, after| D3D12_RESOURCE_BARRIER {
        Type: D3D12_RESOURCE_BARRIER_TYPE_TRANSITION,
        Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
        Anonymous: D3D12_RESOURCE_BARRIER_0 {
            Transition: ManuallyDrop::new(D3D12_RESOURCE_TRANSITION_BARRIER { pResource: std::mem::transmute_copy(&frame), Subresource: 0, StateBefore: before, StateAfter: after }),
        },
    };
    let from = D3D12_TEXTURE_COPY_LOCATION { pResource: std::mem::transmute_copy(&frame), Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX, Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 } };
    let into = D3D12_TEXTURE_COPY_LOCATION { pResource: std::mem::transmute_copy(&back), Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT, Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { PlacedFootprint: place } };
    list.ResourceBarrier(&[turn(D3D12_RESOURCE_STATE_PRESENT, D3D12_RESOURCE_STATE_COPY_SOURCE)]);
    list.CopyTextureRegion(&into, 0, 0, 0, &from, None);
    list.ResourceBarrier(&[turn(D3D12_RESOURCE_STATE_COPY_SOURCE, D3D12_RESOURCE_STATE_PRESENT)]);
    list.Close().map_err(e("list closed"))?;
    queue.ExecuteCommandLists(&[Some(list.cast::<ID3D12CommandList>().map_err(e("list"))?)]);
    let fence: ID3D12Fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE).map_err(e("fence"))?;
    queue.Signal(&fence, 1).map_err(e("signal"))?;
    let began = std::time::Instant::now();
    while fence.GetCompletedValue() < 1 {
        if began.elapsed().as_millis() > 2000 {
            // The buffer is let go of only once the card is done with it: never, here.
            std::mem::forget((back, allocator, list));
            return Err("the graphics card did not answer in two seconds".into());
        }
        std::thread::yield_now();
    }
    let (width, height, pitch) = (place.Footprint.Width as usize, place.Footprint.Height as usize, place.Footprint.RowPitch as usize);
    let mut data = std::ptr::null_mut();
    back.Map(0, None, Some(&mut data)).map_err(e("map"))?;
    let rows = std::slice::from_raw_parts((data as *const u8).add(place.Offset as usize), pitch * (height - 1) + width * 4);
    let bmp = picture(rows, width, height, pitch, desc.Format, 4);
    back.Unmap(0, None);
    let bmp = bmp.ok_or_else(|| format!("format {} not read", desc.Format.0))?;
    std::fs::create_dir_all(&to).map_err(|e| e.to_string())?;
    let name = format!("p{:02}_f{rank:02}_{after:04}ms.bmp", REQUEST.load(Ordering::SeqCst));
    std::fs::write(to.join(&name), bmp).map_err(|e| e.to_string())?;
    Ok(format!("{width}x{height} format {} kept as {name}", desc.Format.0))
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
        queue.ExecuteCommandLists(&[]);
        // Nothing asked: nothing kept.
        chain.Present(0, DXGI_PRESENT(0)).ok().unwrap();
        assert!(!dir.join(".essai-studio").exists());
        ask();
        for _ in 0..FRAMES + 3 {
            chain.Present(0, DXGI_PRESENT(0)).ok().unwrap();
        }
        let _ = DestroyWindow(window);
    }
    println!("{}", std::fs::read_to_string(dir.join("achievements-plugin.log")).unwrap_or_default());
    let kept: Vec<_> = std::fs::read_dir(dir.join(".essai-studio")).unwrap().flatten().map(|e| (e.file_name().into_string().unwrap(), e.metadata().unwrap().len())).collect();
    println!("{kept:?}\n{}", std::fs::read_to_string(dir.join("achievements-plugin.log")).unwrap());
    assert!(kept.len() >= 12 && kept.len() <= FRAMES as usize);
    assert!(kept.iter().all(|(n, len)| n.starts_with("p01_f") && *len == 54 + 160 * 3 * 90));
    let _ = std::fs::remove_dir_all(&dir);
}
