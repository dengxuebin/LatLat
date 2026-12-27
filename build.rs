// Embeds the LatLat manifest and generates a multi-resolution LatLat icon in the Windows resources.
// The icon is drawn here from simple vector-like geometry, so local builds and CI always use the same artwork.
// Writes a binary .res by hand and lets windres only convert it to COFF; no C preprocessor is needed.

fn inside_round_rect(x: f32, y: f32, l: f32, t: f32, r: f32, b: f32, radius: f32) -> bool {
    let cx = x.clamp(l + radius, r - radius);
    let cy = y.clamp(t + radius, b - radius);
    let dx = x - cx;
    let dy = y - cy;
    dx * dx + dy * dy <= radius * radius
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t.clamp(0.0, 1.0))
}

// A clean, compact symbol: four independently placed panes inside a rounded, dark-blue tile.
fn icon_sample(x: f32, y: f32) -> [u8; 4] {
    let outer = (0.055, 0.055, 0.945, 0.945);
    if !inside_round_rect(x, y, outer.0, outer.1, outer.2, outer.3, 0.19) {
        return [0, 0, 0, 0];
    }

    let v = ((x + y) * 0.5 - 0.1) / 0.9;
    let mut rgb = mix([15.0, 29.0, 67.0], [30.0, 43.0, 92.0], v);
    // A restrained luminous edge helps the rounded tile remain distinct at 16 px.
    let edge = ((x - outer.0).min(outer.2 - x).min(y - outer.1).min(outer.3 - y) / 0.035).clamp(0.0, 1.0);
    rgb = mix([37.0, 91.0, 151.0], rgb, edge);

    let panes = [
        (0.18, 0.22, 0.49, 0.64, [75.0, 218.0, 255.0], [57.0, 121.0, 255.0]),
        (0.55, 0.22, 0.82, 0.41, [196.0, 163.0, 255.0], [119.0, 105.0, 255.0]),
        (0.55, 0.47, 0.82, 0.64, [108.0, 245.0, 215.0], [32.0, 191.0, 185.0]),
        (0.18, 0.71, 0.82, 0.83, [255.0, 198.0, 144.0], [247.0, 124.0, 165.0]),
    ];
    for (l, t, r, b, top, bottom) in panes {
        if inside_round_rect(x, y, l, t, r, b, 0.045) {
            let shade = (y - t) / (b - t);
            rgb = mix(top, bottom, shade);
            break;
        }
    }
    [
        rgb[0].round().clamp(0.0, 255.0) as u8,
        rgb[1].round().clamp(0.0, 255.0) as u8,
        rgb[2].round().clamp(0.0, 255.0) as u8,
        255,
    ]
}

fn icon_dib(n: usize) -> Vec<u8> {
    let mut pixels = Vec::with_capacity(n * n * 4);
    let mut alpha = vec![0u8; n * n];
    const AA: usize = 4;
    for y in (0..n).rev() {
        for x in 0..n {
            let mut sum = [0f32; 4];
            for sy in 0..AA {
                for sx in 0..AA {
                    let px = (x as f32 + (sx as f32 + 0.5) / AA as f32) / n as f32;
                    let py = (y as f32 + (sy as f32 + 0.5) / AA as f32) / n as f32;
                    let c = icon_sample(px, py);
                    for k in 0..4 {
                        sum[k] += c[k] as f32;
                    }
                }
            }
            let c = sum.map(|v| (v / (AA * AA) as f32).round().clamp(0.0, 255.0) as u8);
            let at = y * n + x;
            alpha[at] = c[3];
            pixels.extend([c[2], c[1], c[0], c[3]]); // BGRA, bottom-up
        }
    }

    // Classic 1-bit AND mask as well as the 8-bit alpha channel, for older icon consumers.
    let mask_stride = ((n + 31) / 32) * 4;
    let mut mask = vec![0u8; mask_stride * n];
    for y in 0..n {
        for x in 0..n {
            if alpha[y * n + x] < 128 {
                let row = n - 1 - y;
                mask[row * mask_stride + x / 8] |= 0x80 >> (x % 8);
            }
        }
    }

    let mut dib = Vec::with_capacity(40 + pixels.len() + mask.len());
    dib.extend(40u32.to_le_bytes()); // BITMAPINFOHEADER
    dib.extend((n as i32).to_le_bytes());
    dib.extend(((n * 2) as i32).to_le_bytes()); // XOR + AND planes
    dib.extend(1u16.to_le_bytes());
    dib.extend(32u16.to_le_bytes());
    dib.extend(0u32.to_le_bytes()); // BI_RGB
    dib.extend(((pixels.len() + mask.len()) as u32).to_le_bytes());
    dib.extend([0u32; 4].iter().flat_map(|v| v.to_le_bytes()));
    dib.extend(pixels);
    dib.extend(mask);
    dib
}

fn latlat_ico() -> Vec<u8> {
    let sizes = [16usize, 20, 24, 32, 40, 48, 64, 128, 256];
    let images: Vec<Vec<u8>> = sizes.iter().map(|&n| icon_dib(n)).collect();
    let mut ico = vec![0u8, 0, 1, 0];
    ico.extend((sizes.len() as u16).to_le_bytes());
    let mut offset = (6 + sizes.len() * 16) as u32;
    for (n, image) in sizes.iter().zip(&images) {
        ico.push(if *n == 256 { 0 } else { *n as u8 });
        ico.push(if *n == 256 { 0 } else { *n as u8 });
        ico.push(0); // palette colours
        ico.push(0);
        ico.extend(1u16.to_le_bytes());
        ico.extend(32u16.to_le_bytes());
        ico.extend((image.len() as u32).to_le_bytes());
        ico.extend(offset.to_le_bytes());
        offset += image.len() as u32;
    }
    for image in images {
        ico.extend(image);
    }
    ico
}

fn main() {
    println!("cargo:rerun-if-changed=app.manifest");
    let out = std::env::var("OUT_DIR").unwrap();
    let entry = |size: usize, typ: u16, id: u16, lang: u16| {
        let mut h = Vec::new();
        h.extend((size as u32).to_le_bytes());
        h.extend(32u32.to_le_bytes()); // header size
        h.extend([0xFFFF, typ, 0xFFFF, id].iter().flat_map(|w: &u16| w.to_le_bytes()));
        h.extend(0u32.to_le_bytes()); // data version
        h.extend([0u16, lang].iter().flat_map(|w| w.to_le_bytes())); // memory flags, language
        h.extend([0u32; 2].iter().flat_map(|d| d.to_le_bytes())); // version, characteristics
        h
    };
    let mut res = entry(0, 0, 0, 0); // mandatory empty first entry
    let mut add = |typ: u16, id: u16, data: &[u8]| {
        res.extend(entry(data.len(), typ, id, 0x0409));
        res.extend(data);
        res.resize(res.len().next_multiple_of(4), 0);
    };
    add(24, 1, &std::fs::read("app.manifest").unwrap()); // RT_MANIFEST

    // The ICO is generated from LatLat's own artwork: one RT_ICON per size + an RT_GROUP_ICON (id 1).
    let ico = latlat_ico();
    let count = u16::from_le_bytes([ico[4], ico[5]]);
    let mut group = vec![0, 0, 1, 0];
    group.extend(count.to_le_bytes());
    for k in 0..count as usize {
        let e = &ico[6 + 16 * k..22 + 16 * k];
        let size = u32::from_le_bytes(e[8..12].try_into().unwrap()) as usize;
        let offset = u32::from_le_bytes(e[12..16].try_into().unwrap()) as usize;
        add(3, k as u16 + 1, &ico[offset..offset + size]); // RT_ICON
        group.extend(&e[..12]); // width, height, colours, reserved, planes, bit count, bytes
        group.extend((k as u16 + 1).to_le_bytes());
    }
    add(14, 1, &group); // RT_GROUP_ICON
    std::fs::write(format!("{out}/app.res"), res).unwrap();

    let obj = format!("{out}/app.res.o");
    let windres = std::env::var("WINDRES").unwrap_or("windres".into());
    let ok = std::process::Command::new(windres)
        .args(["-J", "res", "-i", &format!("{out}/app.res"), "-O", "coff", "-o", &obj])
        .status()
        .is_ok_and(|s| s.success());
    assert!(ok, "windres failed: set WINDRES to msys2's windres.exe");
    println!("cargo:rustc-link-arg-bins={obj}");
}
