use std::{ffi::c_void, ops::Range, ptr};
use windows::Win32::Globalization::{
    GetStringScripts, SSA_FALLBACK, SSA_GLYPHS, SSA_LINK, ScriptStringAnalyse, ScriptStringCPtoX,
    ScriptStringFree,
};
use windows::Win32::Graphics::Gdi::HDC;
use windows::core::PCWSTR;

pub(super) fn is_latin(name: &[u16]) -> bool {
    if name.iter().all(|&unit| unit < 128) {
        return true;
    }
    let mut code = [0; 6];
    let len =
        unsafe { GetStringScripts(0, PCWSTR(name.as_ptr()), name.len() as i32, Some(&mut code)) };
    len == code.len() as i32 && code == b"Latn;\0".map(u16::from)
}

// 오른쪽에서 왼쪽으로 쓰는 문자가 있으면 문자열 순서와 화면에 보이는 글자 순서가 다를 수 있음
pub(super) fn columns(
    dc: HDC,
    shown: &[u16],
    original_len: usize,
    name_len: Option<usize>,
    width: i32,
) -> Option<impl Iterator<Item = (Range<usize>, bool)>> {
    let retained = shown
        .strip_suffix(&[u16::from(b'.'); 3])
        .unwrap_or(shown)
        .len();
    // 파일명과 숫자, 괄호의 높이를 따로 맞추려고 행 양 끝과 세 경계의 좌우 좌표를 보관
    let mut edges = [width; 8];
    edges[0] = 0;
    let filename_x = if let Some(name_len) = name_len.filter(|n| retained >= n + 2) {
        let shape = Shaped::new(dc, shown)?;
        let mut spare_edges = edges[1..].iter_mut();
        for cut in [name_len, name_len + 2, original_len - 1]
            .into_iter()
            .filter(|&cut| cut < retained)
        {
            for x in [shape.x(cut - 1, true)?, shape.x(cut, false)?] {
                if (1..width).contains(&x) {
                    *spare_edges.next()? = x;
                }
            }
        }
        edges.sort_unstable();
        (0..name_len).rev().find_map(|i| shape.midpoint(i))?
    } else {
        0
    };
    Some((0..edges.len() - 1).filter_map(move |i| {
        let (left, right) = (edges[i], edges[i + 1]);
        (left != right).then_some((
            left as usize..right as usize,
            (left..right).contains(&filename_x),
        ))
    }))
}

struct Shaped(*mut c_void);
impl Shaped {
    fn new(dc: HDC, text: &[u16]) -> Option<Self> {
        let n = i32::try_from(text.len()).ok()?;
        let mut value = ptr::null_mut();
        unsafe {
            ScriptStringAnalyse(
                dc,
                text.as_ptr().cast(),
                n,
                n + n / 2 + 16,
                -1,
                SSA_GLYPHS | SSA_FALLBACK | SSA_LINK,
                0,
                None,
                None,
                None,
                None,
                ptr::null(),
                &mut value,
            )
        }
        .ok()?;
        Some(Self(value))
    }
    fn x(&self, index: usize, trailing: bool) -> Option<i32> {
        unsafe { ScriptStringCPtoX(self.0, index as i32, trailing) }.ok()
    }

    fn midpoint(&self, index: usize) -> Option<i32> {
        let a = self.x(index, false)?;
        let b = self.x(index, true)?;
        (a != b).then_some((a + b) / 2)
    }
}
impl Drop for Shaped {
    fn drop(&mut self) {
        unsafe {
            let _ = ScriptStringFree(&mut self.0);
        }
    }
}
