use super::*;
use rgb_hub::output_form::{self, Field};
use windows_sys::Win32::UI::Controls::{DRAWITEMSTRUCT, ODS_FOCUS, ODS_SELECTED};
const WIDTH: i32 = 704;
const HEIGHT: i32 = 554;
const INPUT: u32 = 0x29303b;
const TILE: u32 = 0x1b2029;
struct Form<'a> {
    family: &'a keyboards::Family,
    fields: Vec<Field>,
    dpi: i32,
    font: HFONT,
}
fn crop(key: &str) -> bool {
    matches!(key, "x" | "y" | "width" | "height")
}
fn display(v: &str) -> &str {
    match v {
        "true" => "On",
        "false" => "Off",
        "canvas" => "Canvas",
        "average" => "Average",
        "ddp" => "DDP",
        "drgb" => "DRGB",
        _ => v,
    }
}
fn position(key: &str, i: i32) -> (i32, i32, i32) {
    match key {
        "brightness" => (40, 143, 138),
        "fps" => (190, 143, 138),
        "mode" => (378, 143, 134),
        "rotation" => (524, 143, 140),
        "mirror" => (524, 186, 140),
        "x" => (378, 275, 134),
        "y" => (524, 275, 140),
        "width" => (378, 336, 134),
        "height" => (524, 336, 140),
        _ => (40, 234 + i * 49, 288),
    }
}
unsafe fn error(h: HWND, msg: &str) {
    MessageBoxW(
        h,
        wide(msg).as_ptr(),
        wide("RGB Nexus").as_ptr(),
        MB_OK | MB_ICONERROR,
    );
}
pub(super) unsafe fn show(owner: HWND, f: &keyboards::Family) {
    let fields = match output_form::load(f.id) {
        Ok(v) => v,
        Err(e) => return error(owner, &e),
    };
    let mut form = Form {
        family: f,
        fields,
        dpi: 96,
        font: null_mut(),
    };
    let mut template = [0u32; 6];
    template[0] = WS_POPUP | WS_CAPTION | WS_SYSMENU | WS_CLIPCHILDREN | DS_MODALFRAME as u32;
    let rc = DialogBoxIndirectParamW(
        GetModuleHandleW(null()),
        template.as_ptr().cast(),
        owner,
        Some(dialog),
        &mut form as *mut _ as isize,
    );
    if !form.font.is_null() {
        DeleteObject(form.font);
    }
    if rc == -1 {
        error(owner, "Cannot open output settings")
    }
}
unsafe fn value(h: HWND, i: usize) -> String {
    let edit = GetDlgItem(h, 100 + i as i32);
    let mut buf = vec![0; GetWindowTextLengthW(edit) as usize + 1];
    let n = GetWindowTextW(edit, buf.as_mut_ptr(), buf.len() as i32);
    String::from_utf16_lossy(&buf[..n as usize])
}
unsafe fn paint(h: HWND, form: &Form) {
    let mut ps = zeroed();
    let dc = BeginPaint(h, &mut ps);
    let mem = CreateCompatibleDC(dc);
    let mut r = zeroed();
    GetClientRect(h, &mut r);
    let bmp = CreateCompatibleBitmap(dc, r.right, r.bottom);
    let prev = SelectObject(mem, bmp);
    let saved = SaveDC(mem);
    SetMapMode(mem, MM_ANISOTROPIC);
    SetWindowExtEx(mem, WIDTH, HEIGHT, null_mut());
    SetViewportExtEx(mem, r.right, r.bottom, null_mut());
    let c = Canvas(mem);
    c.rect(0, 0, WIDTH, HEIGHT, 0, BG);
    c.rect(22, 22, 4, 36, 4, MINT);
    c.text(40, 12, 620, 32, 23, WHITE, form.family.title, false);
    c.text(40, 44, 632, 22, 14, DIM, form.family.models, false);
    c.rect(20, 80, 328, 408, 20, TILE);
    c.rect(358, 80, 326, 408, 20, TILE);
    c.text(40, 91, 288, 24, 16, MINT, "Light output", false);
    c.text(378, 91, 286, 24, 16, MINT, "Mapping", false);
    c.text(378, 186, 136, 30, 15, WHITE, "Mirror", false);
    let extra = form.fields.len() - 9;
    if extra > 0 {
        c.text(40, 184, 288, 23, 16, MINT, "Device settings", false);
    }
    let mut region = [0., 0., 1., 1.];
    let mut brightness = 1.;
    let mut rotation = 0;
    let mut mirror = false;
    let mut average = false;
    for (i, f) in form.fields.iter().enumerate() {
        let (x, y, w) = position(f.key, i as i32);
        let label = match f.key {
            "x" => "Left (%)",
            "y" => "Top (%)",
            "width" => "Width (%)",
            "height" => "Height (%)",
            "panels" => "Panel IDs · comma separated",
            _ => f.label,
        };
        if f.key != "mirror" {
            c.text(x, y - 20, w, 19, 14, DIM, label, false);
        }
        if f.choices.is_empty() {
            c.rect(x, y, w, 30, 10, INPUT);
        }
        let text = value(h, i);
        let number = || {
            text.replace(',', ".")
                .parse::<f32>()
                .unwrap_or(0.)
                .clamp(0., 100.)
                / 100.
        };
        match f.key {
            "brightness" => brightness = number(),
            "x" => region[0] = number(),
            "y" => region[1] = number(),
            "width" => region[2] = number(),
            "height" => region[3] = number(),
            "rotation" => rotation = text.parse::<i32>().unwrap_or(0),
            "mode" => average = text == "average",
            "mirror" => mirror = text == "true",
            _ => {}
        }
    }
    c.text(378, 226, 286, 24, 16, MINT, "Canvas region", false);
    c.rect(378, 382, 286, 86, 12, BG);
    for row in 0..5 {
        for col in 0..20 {
            let x = (col as f32 + 0.5) / 20.;
            let y = (row as f32 + 0.5) / 5.;
            let inside = x >= region[0]
                && x < region[0] + region[2]
                && y >= region[1]
                && y < region[1] + region[3];
            c.rect(
                392 + col * 13,
                394 + row * 13,
                10,
                10,
                4,
                if inside { 0x347963 } else { 0x272d37 },
            );
        }
    }
    c.rect(
        392 + (region[0] * 259.) as i32,
        394 + (region[1] * 64.) as i32,
        ((region[2].min(1. - region[0]) * 259.) as i32).max(1),
        2,
        2,
        MINT,
    );
    if extra == 0 {
        c.text(40, 202, 288, 24, 16, MINT, "Output preview", false);
        c.rect(40, 240, 288, 128, 12, BG);
        for j in 0..6 {
            for i in 0..16 {
                let x = if mirror { 15 - i } else { i };
                let t = if average {
                    0.5
                } else {
                    match rotation {
                        90 => j as f32 / 5.,
                        180 => (15 - x) as f32 / 15.,
                        270 => (5 - j) as f32 / 5.,
                        _ => x as f32 / 15.,
                    }
                };
                let t = (region[0] + t * region[2]).min(1.);
                c.rect(
                    53 + i * 16,
                    254 + j * 17,
                    13,
                    14,
                    5,
                    tone(
                        [
                            (75. + 102. * t) as u8,
                            (235. - 134. * t) as u8,
                            (177. + 78. * t) as u8,
                        ],
                        brightness,
                    ),
                );
            }
        }
        c.text(
            40,
            384,
            288,
            23,
            14,
            DIM,
            "Sample colors · changes apply on save",
            false,
        );
    }
    RestoreDC(mem, saved);
    BitBlt(dc, 0, 0, r.right, r.bottom, mem, 0, 0, SRCCOPY);
    SelectObject(mem, prev);
    DeleteObject(bmp);
    DeleteDC(mem);
    EndPaint(h, &ps);
}
unsafe fn draw_button(item: &DRAWITEMSTRUCT) {
    let dc = item.hDC;
    let saved = SaveDC(dc);
    let r = &item.rcItem;
    let id = item.CtlID as i32;
    let choice = id >= 100;
    let width = if choice { 140 } else { 106 };
    SetMapMode(dc, MM_ANISOTROPIC);
    SetWindowExtEx(dc, width, if choice { 30 } else { 36 }, null_mut());
    SetViewportExtEx(dc, r.right, r.bottom, null_mut());
    let c = Canvas(dc);
    let active = id == IDOK;
    let focus = item.itemState & (ODS_FOCUS | ODS_SELECTED) != 0;
    c.rect(0, 0, width, 36, 0, if choice { TILE } else { BG });
    c.rect(
        0,
        0,
        width - 1,
        if choice { 29 } else { 35 },
        10,
        if active {
            MINT
        } else if focus {
            0x394857
        } else {
            INPUT
        },
    );
    let mut buf = [0; 64];
    let n = GetWindowTextW(item.hwndItem, buf.as_mut_ptr(), 64);
    let text = String::from_utf16_lossy(&buf[..n as usize]);
    if choice {
        c.text(
            10,
            0,
            width - 34,
            30,
            15,
            if text == "true" { MINT } else { WHITE },
            display(&text),
            false,
        );
        c.text(width - 23, 0, 20, 30, 15, DIM, "⌄", true);
    } else {
        c.text(
            0,
            0,
            width,
            36,
            15,
            if active { BG } else { WHITE },
            &text,
            true,
        );
    }
    RestoreDC(dc, saved);
}
unsafe extern "system" fn dialog(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> isize {
    if msg == WM_INITDIALOG {
        let p = l as *mut Form;
        SetWindowLongPtrW(h, GWLP_USERDATA, l);
        SetWindowTextW(
            h,
            wide(&format!("RGB Nexus   ·   {}", (*p).family.title)).as_ptr(),
        );
        let dark = 1i32;
        DwmSetWindowAttribute(h, 20, &dark as *const _ as _, 4);
        let mut r: RECT = zeroed();
        GetWindowRect(GetWindow(h, GW_OWNER), &mut r);
        let dpi = (GetDpiForWindow(h) as i32)
            .min((GetSystemMetrics(SM_CYSCREEN) - 90) * 96 / HEIGHT)
            .max(72);
        (*p).dpi = dpi;
        let scale = |v: i32| v * dpi / 96;
        let mut rect = RECT {
            left: 0,
            top: 0,
            right: scale(WIDTH),
            bottom: scale(HEIGHT),
        };
        AdjustWindowRectExForDpi(
            &mut rect,
            GetWindowLongW(h, GWL_STYLE) as u32,
            0,
            GetWindowLongW(h, GWL_EXSTYLE) as u32,
            dpi as u32,
        );
        let (ww, hh) = (rect.right - rect.left, rect.bottom - rect.top);
        SetWindowPos(
            h,
            null_mut(),
            (r.left + r.right - ww) / 2,
            (r.top + r.bottom - hh) / 2,
            ww,
            hh,
            SWP_NOZORDER,
        );
        (*p).font = CreateFontW(
            -scale(15),
            0,
            0,
            0,
            400,
            0,
            0,
            0,
            1,
            0,
            0,
            5,
            0,
            wide("Segoe UI").as_ptr(),
        );
        let form = &*p;
        let child = |edit: bool,
                     text: &str,
                     style: u32,
                     x: i32,
                     y: i32,
                     width: i32,
                     height: i32,
                     id: i32| {
            let control = CreateWindowExW(
                0,
                wide(if edit { "EDIT" } else { "BUTTON" }).as_ptr(),
                wide(text).as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | style,
                scale(x),
                scale(y),
                scale(width),
                scale(height),
                h,
                id as HMENU,
                GetModuleHandleW(null()),
                null(),
            );
            SendMessageW(control, WM_SETFONT, form.font as usize, 1);
        };
        for (i, f) in form.fields.iter().enumerate() {
            let (x, y, width) = position(f.key, i as i32);
            let id = 100 + i as i32;
            if f.choices.is_empty() {
                let style = ES_AUTOHSCROLL as u32
                    | if matches!(f.key, "token" | "password") {
                        ES_PASSWORD as u32
                    } else {
                        0
                    };
                let text = if crop(f.key) {
                    format!("{}", f.value.parse::<f64>().unwrap_or(0.) * 100.)
                } else {
                    f.value.clone()
                };
                child(true, &text, style, x + 9, y + 5, width - 18, 21, id);
            } else {
                child(false, &f.value, BS_OWNERDRAW as u32, x, y, width, 30, id);
            }
        }
        child(
            false,
            "Cancel",
            BS_OWNERDRAW as u32,
            458,
            502,
            106,
            36,
            IDCANCEL,
        );
        child(false, "Save", BS_OWNERDRAW as u32, 576, 502, 106, 36, IDOK);
        SendMessageW(h, DM_SETDEFID, IDOK as usize, 0);
        return 1;
    }
    let p = GetWindowLongPtrW(h, GWLP_USERDATA) as *const Form;
    if p.is_null() {
        return 0;
    }
    let form = &*p;
    match msg {
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            paint(h, form);
            1
        }
        WM_CTLCOLOREDIT => {
            let dc = w as HDC;
            SetTextColor(dc, rgb(WHITE));
            SetBkColor(dc, rgb(INPUT));
            SetDCBrushColor(dc, rgb(INPUT));
            GetStockObject(DC_BRUSH) as isize
        }
        WM_DRAWITEM => {
            draw_button(&*(l as *const DRAWITEMSTRUCT));
            1
        }
        WM_CLOSE => {
            EndDialog(h, 0);
            1
        }
        WM_COMMAND => {
            let id = w as u16 as i32;
            if id == IDCANCEL {
                EndDialog(h, 0);
                return 1;
            }
            if id == IDOK {
                let values = form
                    .fields
                    .iter()
                    .enumerate()
                    .map(|(i, f)| {
                        let s = value(h, i);
                        if crop(f.key) {
                            s.replace(',', ".")
                                .parse::<f64>()
                                .map(|n| (n / 100.).to_string())
                                .unwrap_or(s)
                        } else {
                            s
                        }
                    })
                    .collect::<Vec<_>>();
                match output_form::save(form.family.id, &values) {
                    Ok(()) => {
                        EndDialog(h, 1);
                    }
                    Err(e) => error(h, &e),
                }
            } else if id >= 100 {
                if let Some(f) = form.fields.get((id - 100) as usize) {
                    if !f.choices.is_empty() && w >> 16 == 0 {
                        let hwnd = GetDlgItem(h, id);
                        let mut r = zeroed();
                        GetWindowRect(hwnd, &mut r);
                        let menu = CreatePopupMenu();
                        for (i, v) in f.choices.iter().enumerate() {
                            AppendMenuW(menu, MF_STRING, i + 1, wide(display(v)).as_ptr());
                        }
                        let n = TrackPopupMenu(menu, TPM_RETURNCMD, r.left, r.bottom, 0, h, null());
                        DestroyMenu(menu);
                        if n > 0 {
                            SetWindowTextW(hwnd, wide(f.choices[n as usize - 1]).as_ptr());
                            InvalidateRect(hwnd, null(), 0);
                        }
                    }
                    InvalidateRect(h, null(), 0);
                }
            }
            1
        }
        _ => 0,
    }
}
