use super::prelude::*;
use windows::Win32::UI::Controls::{
    BP_PAINTPARAMS, BPBF_TOPDOWNDIB, BPPF_ERASE, BeginBufferedPaint, BufferedPaintInit,
    BufferedPaintUnInit, EndBufferedPaint,
};

// Windows가 UI 스레드에서 그리기 버퍼를 재사용할 수 있도록 창보다 먼저 초기화
pub(super) struct PaintBuffers;

impl PaintBuffers {
    pub(super) fn init() -> Option<Self> {
        unsafe { BufferedPaintInit() }.ok().map(|()| Self)
    }
}

impl Drop for PaintBuffers {
    fn drop(&mut self) {
        let _ = unsafe { BufferedPaintUnInit() };
    }
}

pub(super) fn paint_client(hwnd: HWND, dc: HDC, paint: impl Fn(HDC, RECT)) -> bool {
    if dc.is_invalid() {
        return false;
    }
    let Some(client) = win32::client_rect(hwnd) else {
        return false;
    };
    paint_buffered(dc, client, |dc| paint(dc, client));
    true
}

pub(super) fn paint_buffered(dc: HDC, rect: RECT, paint: impl Fn(HDC)) {
    render(dc, rect, &|dc| {
        paint(dc);
        Some(true)
    });
}

pub(super) fn paint_item(
    item: &DRAWITEMSTRUCT,
    paint: impl Fn(&DRAWITEMSTRUCT) -> Option<bool>,
) -> Option<bool> {
    render(item.hDC, item.rcItem, &|dc| {
        paint(&DRAWITEMSTRUCT { hDC: dc, ..*item })
    })
}

fn render(dc: HDC, rect: RECT, paint: &dyn Fn(HDC) -> Option<bool>) -> Option<bool> {
    let mut clip = RECT::default();
    let mut region = RECT::default();
    if unsafe { GetObjectType(HGDIOBJ(dc.0)) } == OBJ_MEMDC.0 as u32
        || unsafe { GetClipBox(dc, &mut clip) }.0 <= NULLREGION.0
        || !unsafe { IntersectRect(&mut region, &rect, &clip) }.as_bool()
    {
        return paint(dc);
    }
    buffered(dc, &region, paint)
}

fn buffered(dc: HDC, region: &RECT, paint: &dyn Fn(HDC) -> Option<bool>) -> Option<bool> {
    let params = BP_PAINTPARAMS {
        cbSize: size_of::<BP_PAINTPARAMS>() as u32,
        dwFlags: BPPF_ERASE,
        ..Default::default()
    };
    let mut buffer = HDC::default();
    let handle =
        unsafe { BeginBufferedPaint(dc, region, BPBF_TOPDOWNDIB, Some(&params), &mut buffer) };
    if handle != 0 {
        let result = paint(buffer);
        // 담당하지 않는 항목은 Windows가 그리므로 빈 버퍼를 복사하지 않음
        let commit = result == Some(true);
        let end = unsafe { EndBufferedPaint(handle, commit) };
        if !commit || end.is_ok() {
            return result;
        }
    }
    paint(dc)
}

pub(super) const fn dib_pixel(color: COLORREF) -> u32 {
    color.0.swap_bytes() >> 8
}

pub(super) struct MemoryBitmap {
    // DC와 비트맵을 해제하기 전에 원래 GDI 개체가 선택되도록 필드 순서 유지
    _selection: SelectedGdiObject,
    dc: DeviceContext,
    _bitmap: Owned<HBITMAP>,
    bits: std::ptr::NonNull<u32>,
    width: i32,
    height: i32,
}

// UI 스레드 안에서 도형과 글자 측정용 DIB를 공유
thread_local! {
    static SCRATCH: std::cell::Cell<Option<MemoryBitmap>> = const { std::cell::Cell::new(None) };
}

impl MemoryBitmap {
    pub(super) fn new(destination: HDC, width: i32, height: i32) -> Option<Self> {
        if width <= 0 || height <= 0 {
            return None;
        }
        let len = (width as usize).checked_mul(height as usize)?;
        if len > isize::MAX as usize / size_of::<u32>() {
            return None;
        }
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        unsafe {
            let mut bits = std::ptr::null_mut();
            let bitmap = Owned::new(
                CreateDIBSection(Some(destination), &info, DIB_RGB_COLORS, &mut bits, None, 0)
                    .ok()?,
            );
            let bits = std::ptr::NonNull::new(bits.cast())?;
            let dc = DeviceContext::compatible(destination)?;
            let selection = SelectedGdiObject::try_select(dc.handle(), (*bitmap).into())?;
            Some(Self {
                _selection: selection,
                dc,
                _bitmap: bitmap,
                bits,
                width,
                height,
            })
        }
    }

    pub(super) fn scratch(dc: HDC, width: i32, height: i32) -> Option<Self> {
        if width <= 0 || height <= 0 {
            return None;
        }
        SCRATCH
            .take()
            .filter(|b| b.width >= width && b.height >= height)
            .or_else(|| Self::new(dc, width, height))
    }

    pub(super) fn stride(&self) -> usize {
        self.width as usize
    }

    pub(super) fn copy_to(&self, dc: HDC, rect: RECT) -> Option<()> {
        let (w, h) = rect_size(rect);
        let src = Some(self.dc());
        unsafe { BitBlt(dc, rect.left, rect.top, w, h, src, 0, 0, SRCCOPY) }.ok()
    }

    pub(super) fn recycle(self) {
        SCRATCH.set(Some(self));
    }

    pub(super) fn dc(&self) -> HDC {
        self.dc.handle()
    }

    #[cfg(test)]
    pub(super) fn for_test(width: i32, height: i32) -> Self {
        Self::new(HDC::default(), width, height).unwrap()
    }

    #[cfg(test)]
    pub(super) fn pixel_at(&self, x: i32, y: i32) -> windows::Win32::Foundation::COLORREF {
        unsafe { GetPixel(self.dc(), x, y) }
    }

    pub(super) fn pixels(&mut self) -> &mut [u32] {
        unsafe {
            // 픽셀 버퍼를 직접 읽거나 쓰기 전에 GDI의 그리기 작업이 끝나야 함
            let _ = GdiFlush();
            std::slice::from_raw_parts_mut(
                self.bits.as_ptr(),
                self.width as usize * self.height as usize,
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{geometry::edges, shapes};
    use super::*;

    #[test]
    fn buffered_updates_keep_client_coordinates_and_discard_unhandled_items() {
        let _buffers = PaintBuffers::init();
        let surface = MemoryBitmap::for_test(32, 24);
        let area = edges(4, 6, 28, 20);
        let bg = COLORREF(0x306090);
        let color = COLORREF(0x603010);
        let dc = surface.dc();
        for result in [Some(true), Some(false), None] {
            shapes::fill(dc, &edges(0, 0, 32, 24), bg);
            let actual = buffered(dc, &area, &|buffer| {
                // 버퍼를 얻지 못해 직접 그릴 때도 처리하지 않는 부분에는 쓰지 않음
                if buffer != dc || result == Some(true) {
                    shapes::fill(buffer, &area, color);
                }
                result
            });
            assert_eq!(actual, result);
            let expected = if result == Some(true) { color } else { bg };
            for (x, y) in [(4, 6), (27, 19)] {
                assert_eq!(surface.pixel_at(x, y), expected);
            }
            for (x, y) in [(3, 5), (28, 20)] {
                assert_eq!(surface.pixel_at(x, y), bg);
            }
        }
    }
}
