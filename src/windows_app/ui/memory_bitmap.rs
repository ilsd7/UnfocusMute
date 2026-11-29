use super::geometry::{point, positive_rect_size};
use super::win32::{DeviceContext, SelectedGdiObject};
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CreateDIBSection, DIB_RGB_COLORS, GdiFlush,
    GetClipBox, GetObjectType, HBITMAP, HDC, HGDIOBJ, IntersectRect, NULLREGION, OBJ_MEMDC,
    SRCCOPY, SetWindowOrgEx,
};
use windows::Win32::UI::Controls::DRAWITEMSTRUCT;
use windows::core::Owned;

pub(super) fn paint_client(hwnd: HWND, dc: HDC, paint: impl Fn(HDC, RECT)) -> bool {
    if dc.is_invalid() {
        return false;
    }
    let Some(client) = super::win32::client_rect(hwnd) else {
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
    // 바뀐 부분만 버퍼에 담되, 행과 창 장식은 원래 좌표 그대로 그림
    let origin = point(region.left, region.top);
    let width = region.right - region.left;
    let height = region.bottom - region.top;
    if let Some(surface) = MemoryBitmap::new(dc, width, height)
        && unsafe { SetWindowOrgEx(surface.dc(), origin.x, origin.y, None) }.as_bool()
    {
        let result = paint(surface.dc());
        // 담당하지 않는 항목은 Windows가 그리므로 빈 비트맵을 복사하지 않음
        if result != Some(true) || blit((dc, origin), (surface.dc(), origin), (width, height)) {
            return result;
        }
    }
    paint(dc)
}

pub(super) fn edit_region(dc: HDC, rect: RECT, edit: impl FnOnce(&mut [u32]) -> bool) {
    if dc.0.is_null() {
        return;
    }
    let size = positive_rect_size(rect);
    let Some(mut bitmap) = MemoryBitmap::new(dc, size.0, size.1) else {
        return;
    };
    let original = (dc, point(rect.left, rect.top));
    let buffer = (bitmap.dc(), POINT::default());
    if blit(buffer, original, size) && edit(bitmap.pixels()) {
        blit(original, buffer, size);
    }
}

fn blit((to, dst): (HDC, POINT), (from, src): (HDC, POINT), (width, height): (i32, i32)) -> bool {
    unsafe {
        BitBlt(
            to,
            dst.x,
            dst.y,
            width,
            height,
            Some(from),
            src.x,
            src.y,
            SRCCOPY,
        )
    }
    .is_ok()
}

pub(super) struct MemoryBitmap {
    // DC와 비트맵을 해제하기 전에 원래 GDI 개체가 선택되도록 필드 순서 유지
    _selection: SelectedGdiObject,
    dc: DeviceContext,
    _bitmap: Owned<HBITMAP>,
    bits: std::ptr::NonNull<u32>,
    len: usize,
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
                len,
            })
        }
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
        unsafe { windows::Win32::Graphics::Gdi::GetPixel(self.dc(), x, y) }
    }

    pub(super) fn pixels(&mut self) -> &mut [u32] {
        unsafe {
            // 픽셀 버퍼를 직접 읽거나 쓰기 전에 GDI의 그리기 작업이 끝나야 함
            let _ = GdiFlush();
            std::slice::from_raw_parts_mut(self.bits.as_ptr(), self.len)
        }
    }
}
