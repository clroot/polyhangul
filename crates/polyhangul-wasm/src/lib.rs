//! `polyhangul` 코어를 외부 의존성 없는 수동 WASM ABI로 노출하는 얇은 브리지.
//! 비즈니스 로직은 모두 `polyhangul`에 있다.

use std::alloc::{Layout, alloc as rust_alloc, dealloc as rust_dealloc};
use std::cell::{RefCell, UnsafeCell};
use std::ptr;
use std::slice;
use std::str;

use polyhangul::{self as core, FinalSound, Josa};

const IN_BUF_CAP: usize = 8192;
const OUT_SHRINK_THRESHOLD_BYTES: usize = 65_536;
const OUT_KEEP_BYTES: usize = 8192;
const OUT_SHRINK_THRESHOLD_U32: usize = OUT_SHRINK_THRESHOLD_BYTES / 4;
const OUT_KEEP_U32: usize = OUT_KEEP_BYTES / 4;

#[repr(align(4))]
struct AlignedScratch(UnsafeCell<[u8; IN_BUF_CAP]>);

// WASM은 단일 스레드 동기 실행이므로 스크래치 버퍼 접근이 경합하지 않는다.
unsafe impl Sync for AlignedScratch {}

static IN_BUF: AlignedScratch = AlignedScratch(UnsafeCell::new([0; IN_BUF_CAP]));

thread_local! {
    static OUT_BYTES: RefCell<Vec<u8>> = RefCell::new(Vec::with_capacity(256));
    static OUT_U32: RefCell<Vec<u32>> = RefCell::new(Vec::with_capacity(64));
}

fn read_bytes<'a>(ptr: *const u8, len: usize) -> &'a [u8] {
    if len == 0 {
        return &[];
    }
    unsafe { slice::from_raw_parts(ptr, len) }
}

fn read_str<'a>(ptr: *const u8, len: usize) -> &'a str {
    str::from_utf8(read_bytes(ptr, len)).unwrap_or("")
}

fn write_out_str(s: &str) -> usize {
    OUT_BYTES.with(|cell| {
        let mut buf = cell.borrow_mut();
        if buf.capacity() > OUT_SHRINK_THRESHOLD_BYTES {
            buf.clear();
            buf.shrink_to(OUT_KEEP_BYTES);
        } else {
            buf.clear();
        }
        buf.extend_from_slice(s.as_bytes());
        buf.len()
    })
}

fn with_out_u32(f: impl FnOnce(&mut Vec<u32>) -> usize) -> usize {
    OUT_U32.with(|cell| {
        let mut buf = cell.borrow_mut();
        if buf.capacity() > OUT_SHRINK_THRESHOLD_U32 {
            buf.clear();
            buf.shrink_to(OUT_KEEP_U32);
        } else {
            buf.clear();
        }
        f(&mut buf)
    })
}

fn single_char(s: &str) -> Option<char> {
    let mut chars = s.chars();
    chars.next().filter(|_| chars.next().is_none())
}

#[unsafe(no_mangle)]
pub extern "C" fn in_buf_ptr() -> *mut u8 {
    IN_BUF.0.get() as *mut u8
}

#[unsafe(no_mangle)]
pub extern "C" fn in_buf_cap() -> usize {
    IN_BUF_CAP
}

#[unsafe(no_mangle)]
pub extern "C" fn out_bytes_ptr() -> *const u8 {
    OUT_BYTES.with(|cell| cell.borrow().as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn out_u32_ptr() -> *const u32 {
    OUT_U32.with(|cell| cell.borrow().as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn alloc(len: usize) -> *mut u8 {
    if len == 0 {
        return ptr::NonNull::<u32>::dangling().as_ptr() as *mut u8;
    }
    let Ok(layout) = Layout::from_size_align(len, 4) else {
        return ptr::null_mut();
    };
    unsafe { rust_alloc(layout) }
}

/// `alloc`으로 할당한 버퍼를 해제한다.
///
/// # Safety
/// `ptr`는 동일한 `len`으로 `alloc`이 반환한 유효한 포인터여야 하며 한 번만 해제해야 한다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dealloc(ptr: *mut u8, len: usize) {
    if len == 0 || ptr.is_null() {
        return;
    }
    if let Ok(layout) = Layout::from_size_align(len, 4) {
        unsafe { rust_dealloc(ptr, layout) };
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn disassemble(ptr: *const u8, len: usize) -> usize {
    write_out_str(&core::disassemble(read_str(ptr, len)))
}

#[unsafe(no_mangle)]
pub extern "C" fn assemble(ptr: *const u8, len: usize) -> usize {
    write_out_str(&core::assemble(read_str(ptr, len)))
}

#[unsafe(no_mangle)]
pub extern "C" fn normalize(ptr: *const u8, len: usize) -> usize {
    write_out_str(&core::normalize(read_str(ptr, len)))
}

#[unsafe(no_mangle)]
pub extern "C" fn stroke_count(ptr: *const u8, len: usize) -> u32 {
    core::stroke_count(read_str(ptr, len))
}

#[unsafe(no_mangle)]
pub extern "C" fn decompose_char(cp: u32) -> u32 {
    let Some(c) = char::from_u32(cp) else { return 0 };
    let Some(s) = core::decompose(c) else { return 0 };
    with_out_u32(|buf| {
        buf.extend_from_slice(&[
            s.choseong as u32,
            s.jungseong as u32,
            s.jongseong.map_or(0, |j| j as u32),
        ]);
        1
    }) as u32
}

#[unsafe(no_mangle)]
pub extern "C" fn decompose_str(ptr: *const u8, len: usize) -> u32 {
    let normalized = core::normalize(read_str(ptr, len));
    let Some(c) = single_char(&normalized) else { return 0 };
    let Some(s) = core::decompose(c) else { return 0 };
    with_out_u32(|buf| {
        buf.extend_from_slice(&[
            s.choseong as u32,
            s.jungseong as u32,
            s.jongseong.map_or(0, |j| j as u32),
        ]);
        1
    }) as u32
}

#[unsafe(no_mangle)]
pub extern "C" fn compose(cho: u32, jung: u32, jong: u32) -> u32 {
    let (Some(cho), Some(jung)) = (char::from_u32(cho), char::from_u32(jung)) else {
        return 0;
    };
    let jong = if jong == 0 {
        None
    } else {
        let Some(j) = char::from_u32(jong) else { return 0 };
        Some(j)
    };
    core::compose(cho, jung, jong).map_or(0, |c| c as u32)
}

#[unsafe(no_mangle)]
pub extern "C" fn choseong(ptr: *const u8, len: usize) -> usize {
    write_out_str(&core::choseong(read_str(ptr, len)))
}

#[unsafe(no_mangle)]
pub extern "C" fn matches(t_ptr: *const u8, t_len: usize, q_ptr: *const u8, q_len: usize) -> u32 {
    u32::from(core::matches(read_str(t_ptr, t_len), read_str(q_ptr, q_len)))
}

#[unsafe(no_mangle)]
pub extern "C" fn find(t_ptr: *const u8, t_len: usize, q_ptr: *const u8, q_len: usize) -> u32 {
    let text = read_str(t_ptr, t_len);
    let query = read_str(q_ptr, q_len);
    let Some(range) = core::find(text, query) else {
        return 0;
    };
    let start = text[..range.start].encode_utf16().count() as u32;
    let end = start + text[range.start..range.end].encode_utf16().count() as u32;
    with_out_u32(|buf| {
        buf.extend_from_slice(&[start, end]);
        1
    }) as u32
}

#[unsafe(no_mangle)]
pub extern "C" fn find_all(
    t_ptr: *const u8,
    t_len: usize,
    q_ptr: *const u8,
    q_len: usize,
) -> usize {
    let text = read_str(t_ptr, t_len);
    let query = read_str(q_ptr, q_len);
    let ranges = core::find_all(text, query);
    with_out_u32(|buf| {
        buf.reserve(ranges.len() * 2);
        let mut cursor_byte = 0usize;
        let mut cursor_utf16 = 0u32;
        for range in ranges {
            if range.start >= cursor_byte {
                cursor_utf16 += text[cursor_byte..range.start].encode_utf16().count() as u32;
                cursor_byte = range.start;
            } else {
                cursor_utf16 = text[..range.start].encode_utf16().count() as u32;
                cursor_byte = range.start;
            }
            let end = cursor_utf16 + text[range.start..range.end].encode_utf16().count() as u32;
            buf.push(cursor_utf16);
            buf.push(end);
        }
        buf.len() / 2
    })
}

/// `[u32_le len][utf8 bytes]...` 형식의 배치 버퍼를 순회하며 일치하는 0-based 인덱스를 반환한다.
#[unsafe(no_mangle)]
pub extern "C" fn match_indices(
    b_ptr: *const u8,
    b_len: usize,
    q_ptr: *const u8,
    q_len: usize,
) -> usize {
    let batch = read_bytes(b_ptr, b_len);
    let query = read_str(q_ptr, q_len);
    with_out_u32(|buf| {
        let mut offset = 0usize;
        let mut idx = 0u32;
        while offset + 4 <= batch.len() {
            let item_len = u32::from_le_bytes([
                batch[offset],
                batch[offset + 1],
                batch[offset + 2],
                batch[offset + 3],
            ]) as usize;
            offset += 4;
            let Some(end) = offset.checked_add(item_len) else {
                break;
            };
            if end > batch.len() {
                break;
            }
            let text = str::from_utf8(&batch[offset..end]).unwrap_or("");
            if core::matches(text, query) {
                buf.push(idx);
            }
            offset = end;
            idx += 1;
        }
        buf.len()
    })
}

/// `josa_id * 3 + form_idx` 반환 (`0`: 받침, `1`: 모음, `2`: 미상). 잘못된 ID면 `u32::MAX`.
#[unsafe(no_mangle)]
pub extern "C" fn josa_pick_index(w_ptr: *const u8, w_len: usize, josa_id: u32) -> u32 {
    let Some(&particle) = Josa::ALL.get(josa_id as usize) else {
        return u32::MAX;
    };
    let picked = core::josa_pick(read_str(w_ptr, w_len), particle);
    let form_idx = if picked == core::josa_pick("책", particle) {
        0
    } else if picked == core::josa_pick("나무", particle) {
        1
    } else {
        2
    };
    josa_id * 3 + form_idx
}

#[unsafe(no_mangle)]
pub extern "C" fn final_sound(ptr: *const u8, len: usize) -> u32 {
    match core::final_sound(read_str(ptr, len)) {
        FinalSound::Vowel => 0,
        FinalSound::Rieul => 1,
        FinalSound::Consonant => 2,
        FinalSound::Unknown => 3,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn has_batchim(ptr: *const u8, len: usize) -> u32 {
    u32::from(core::has_batchim(read_str(ptr, len)))
}

#[unsafe(no_mangle)]
pub extern "C" fn pronounce(ptr: *const u8, len: usize) -> usize {
    write_out_str(&core::pronounce(read_str(ptr, len)))
}

#[unsafe(no_mangle)]
pub extern "C" fn romanize(ptr: *const u8, len: usize) -> usize {
    write_out_str(&core::romanize(read_str(ptr, len)))
}

#[unsafe(no_mangle)]
pub extern "C" fn qwerty_to_hangul(ptr: *const u8, len: usize) -> usize {
    write_out_str(&core::qwerty_to_hangul(read_str(ptr, len)))
}

#[unsafe(no_mangle)]
pub extern "C" fn hangul_to_qwerty(ptr: *const u8, len: usize) -> usize {
    write_out_str(&core::hangul_to_qwerty(read_str(ptr, len)))
}

#[unsafe(no_mangle)]
pub extern "C" fn number_to_hangul(n: i64, spacing: u32) -> usize {
    write_out_str(&core::number_to_hangul(n, spacing != 0))
}

#[unsafe(no_mangle)]
pub extern "C" fn number_to_mixed(n: i64, spacing: u32) -> usize {
    write_out_str(&core::number_to_mixed(n, spacing != 0))
}

#[unsafe(no_mangle)]
pub extern "C" fn amount_to_hangul(n: u64) -> usize {
    write_out_str(&core::amount_to_hangul(n))
}

#[unsafe(no_mangle)]
pub extern "C" fn native_number(n: u32, counter: u32) -> usize {
    match core::native_number(n, counter != 0) {
        Some(s) => write_out_str(&s),
        None => 0,
    }
}
