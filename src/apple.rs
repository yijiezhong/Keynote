//! AppleScript bridge for operations that must be done by Keynote itself.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::{schema, tst, write};

fn temp_script() -> PathBuf {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    std::env::temp_dir().join(format!("kn_as_{}_{}.applescript", std::process::id(), nanos))
}

pub fn run(script: &str, args: &[String]) -> Result<String, String> {
    let path = temp_script();
    fs::write(&path, script).map_err(|e| e.to_string())?;
    let out = Command::new("osascript")
        .arg(&path)
        .args(args)
        .output()
        .map_err(|e| e.to_string());
    let _ = fs::remove_file(&path);
    let out = out?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if err.is_empty() { "osascript 执行失败".into() } else { err });
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

const NEW_DECK: &str = r#"
on run argv
	set outPath to item 1 of argv
	set themeName to item 2 of argv
	set layoutName to item 3 of argv
	set titleText to item 4 of argv
	set bodyText to item 5 of argv
	tell application id "com.apple.Keynote"
		set themeRef to theme themeName
		set d to make new document with properties {document theme: themeRef}
		set L to missing value
		repeat with x in slide layouts of d
			if (name of x) is layoutName then
				set L to x
				exit repeat
			end if
		end repeat
		if L is missing value then
			close d saving no
			error "找不到版式：" & layoutName
		end if
		set s to slide 1 of d
		set base layout of s to L
		if titleText is not "" then set object text of default title item of s to titleText
		if bodyText is not "" then set object text of default body item of s to bodyText
		save d in POSIX file outPath
		close d saving no
	end tell
	return "ok"
end run
"#;

pub fn new_deck(
    out: &str,
    theme: Option<&str>,
    layout: Option<&str>,
    title: &str,
    body: &str,
    force: bool,
) -> Result<(String, String), String> {
    let out_path = Path::new(out);
    if out_path.exists() && !force {
        return Err(format!("输出已存在：{out}（加 --force 覆盖）"));
    }
    if let Some(parent) = out_path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let abs = if out_path.is_absolute() {
        out_path.to_path_buf()
    } else {
        std::env::current_dir().map_err(|e| e.to_string())?.join(out_path)
    };
    let abs = abs.to_string_lossy().to_string();

    let themes: Vec<String> = match theme {
        Some(t) => vec![t.to_string()],
        None => vec!["基本（白色）".into(), "Basic White".into()],
    };
    let layouts: Vec<String> = match layout {
        Some(l) => vec![l.to_string()],
        None => vec!["标题与项目符号".into(), "Title & Bullets".into()],
    };
    let mut errors = Vec::new();
    for t in &themes {
        for l in &layouts {
            let args = vec![abs.clone(), t.clone(), l.clone(), title.to_string(), body.to_string()];
            match run(NEW_DECK, &args) {
                Ok(_) => {
                    let size = fs::metadata(&abs).map(|m| m.len()).unwrap_or(0);
                    if size > 1000 {
                        return Ok((t.clone(), l.clone()));
                    }
                    errors.push(format!("{t} / {l}: 生成文件过小 {size}"));
                }
                Err(e) => {
                    errors.push(format!("{t} / {l}: {e}"));
                    let _ = fs::remove_file(&abs);
                }
            }
        }
    }
    Err(format!("创建失败：{}", errors.last().cloned().unwrap_or_default()))
}


const ADD_SLIDE: &str = r#"
on run argv
	set srcPath to item 1 of argv
	set dstPath to item 2 of argv
	set layoutName to item 3 of argv
	set titleText to item 4 of argv
	set bodyText to item 5 of argv
	set afterPos to (item 6 of argv) as integer
	set srcName to item 7 of argv
	set replacePage to (item 8 of argv) as integer
	tell application id "com.apple.Keynote"
		set d to missing value
		repeat with x in documents
			if (name of x as text) is srcName then set d to x
		end repeat
		if d is missing value then return "ERR_NO_DOC"
		set L to missing value
		set names to ""
		repeat with x in slide layouts of d
			set nm to name of x as text
			set names to names & nm & "|"
			if nm is layoutName then set L to x
		end repeat
		if L is missing value then
			close d saving no
			return "ERR_NO_LAYOUT|" & names
		end if
		set total to count of slides of d
		if replacePage is greater than 0 then
			set oldSlide to slide replacePage of d
			set oldTitle to ""
			set oldBody to ""
			try
				set oldTitle to object text of default title item of oldSlide as text
			end try
			try
				set oldBody to object text of default body item of oldSlide as text
			end try
			set s to make new slide at after slide replacePage of d with properties {base layout: L}
			if oldTitle is not "" then
				try
					set object text of default title item of s to oldTitle
				end try
			end if
			if oldBody is not "" then
				try
					set object text of default body item of s to oldBody
				end try
			end if
			delete oldSlide
		else
			if afterPos is less than or equal to 0 or afterPos is greater than or equal to total then
				set s to make new slide at end of slides of d with properties {base layout: L}
			else
				set s to make new slide at after slide afterPos of d with properties {base layout: L}
			end if
			if titleText is not "" then
				try
					set object text of default title item of s to titleText
				end try
			end if
			if bodyText is not "" then
				try
					set object text of default body item of s to bodyText
				end try
			end if
		end if
		save d in POSIX file dstPath
		set n to count of slides of d
		close d saving no
		return "OK|" & n
	end tell
end run
"#;

pub fn add_slide(
    src: &str,
    dst: &str,
    layout: &str,
    title: &str,
    body: &str,
    after: i64,
    replace: i64,
) -> Result<usize, String> {
    let src_abs = std::path::absolute(src).map_err(|e| e.to_string())?;
    let dst_abs = std::path::absolute(dst).map_err(|e| e.to_string())?;
    let src_name = Path::new(src)
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .ok_or("源路径缺少文件名")?;
    let _ = run(r#"tell application id "com.apple.Keynote" to close every document saving no"#, &[]);
    let _ = Command::new("open")
        .args(["-b", "com.apple.Keynote", &src_abs.to_string_lossy()])
        .status();
    std::thread::sleep(std::time::Duration::from_secs(2));
    let args = vec![
        src_abs.to_string_lossy().to_string(),
        dst_abs.to_string_lossy().to_string(),
        layout.to_string(),
        title.to_string(),
        body.to_string(),
        after.to_string(),
        src_name,
        replace.to_string(),
    ];
    let out = run(ADD_SLIDE, &args)?;
    if let Some(rest) = out.strip_prefix("OK|") {
        return rest.parse::<usize>().map_err(|e| e.to_string());
    }
    if let Some(rest) = out.strip_prefix("ERR_NO_LAYOUT|") {
        let names: Vec<&str> = rest.split('|').filter(|s| !s.is_empty()).collect();
        return Err(format!("找不到版式「{layout}」；可用：{}", names.join("、")));
    }
    if out == "ERR_NO_DOC" {
        return Err(format!("Keynote 未打开源文件：{src}"));
    }
    Err(format!("未预期返回：{out}"))
}


const INSERT_IMAGE: &str = r#"
on run argv
	set imgPath to item 1 of argv
	set pageNum to (item 2 of argv) as integer
	tell application id "com.apple.Keynote"
		activate
		delay 1
		set d to document 1
		set s to slide pageNum of d
		if pageNum > 1 then
			show s
			delay 1
		end if
		set n0 to count of images of s
	end tell
	repeat with attempt from 1 to 3
		set the clipboard to ""
		delay 0.3
		set the clipboard to (read (POSIX file imgPath) as JPEG picture)
		delay 1
		tell application id "com.apple.Keynote"
			activate
			delay 1
		end tell
		tell application "System Events"
			keystroke "v" using command down
		end tell
		delay 3
		tell application id "com.apple.Keynote"
			set d to document 1
			set s to slide pageNum of d
			set n1 to count of images of s
			if n1 > n0 then
				-- 第三个参数是可选位置（x,y）；空字符串表示不动
				set posArg to ""
				if (count of argv) >= 3 then set posArg to item 3 of argv
				if posArg is not "" then
					set AppleScript's text item delimiters to ","
					set px to (text item 1 of posArg) as integer
					set py to (text item 2 of posArg) as integer
					set AppleScript's text item delimiters to ""
					set position of image n1 of s to {px, py}
				end if
				save d
				close d saving no
				return "ok:" & n1
			end if
		end tell
	end repeat
	tell application id "com.apple.Keynote"
		close document 1 saving no
	end tell
	error "粘贴 3 次仍未插入图片（剪贴板或辅助功能权限异常）"
end run
"#;

pub fn insert_image_paste(src: &str, dst: &str, page: usize, image: &str) -> Result<usize, String> {
    let src_abs = std::path::absolute(src).map_err(|e| e.to_string())?;
    let dst_abs = std::path::absolute(dst).map_err(|e| e.to_string())?;
    let img_abs = std::path::absolute(image).map_err(|e| e.to_string())?;
    fs::copy(&src_abs, &dst_abs).map_err(|e| e.to_string())?;
    let _ = run(r#"tell application id "com.apple.Keynote" to close every document saving no"#, &[]);
    let _ = Command::new("open")
        .args(["-b", "com.apple.Keynote", &dst_abs.to_string_lossy()])
        .status();
    std::thread::sleep(std::time::Duration::from_secs(2));
    let args = vec![img_abs.to_string_lossy().to_string(), page.to_string()];
    let out = run(INSERT_IMAGE, &args)?;
    if let Some(rest) = out.strip_prefix("ok:") {
        return rest.parse::<usize>().map_err(|e| e.to_string());
    }
    Err(format!("粘贴失败：{out}"))
}


const DELETE_SLIDE: &str = r#"
on run argv
	set dstPath to item 1 of argv
	set pageNum to (item 2 of argv) as integer
	tell application id "com.apple.Keynote"
		set d to document 1
		delete slide pageNum of d
		save d in POSIX file dstPath
		set n to count of slides of d
		close d saving no
		return "ok:" & n
	end tell
end run
"#;

const DUPLICATE_SLIDE: &str = r#"
on run argv
	set dstPath to item 1 of argv
	set pageNum to (item 2 of argv) as integer
	tell application id "com.apple.Keynote"
		set d to document 1
		duplicate slide pageNum of d to after slide pageNum of d
		save d in POSIX file dstPath
		set n to count of slides of d
		close d saving no
		return "ok:" & n
	end tell
end run
"#;

fn open_keynote_doc(src: &str) -> Result<(), String> {
    let src_abs = std::path::absolute(src).map_err(|e| e.to_string())?;
    let _ = run(r#"tell application id "com.apple.Keynote" to close every document saving no"#, &[]);
    let _ = Command::new("open")
        .args(["-b", "com.apple.Keynote", &src_abs.to_string_lossy()])
        .status();
    std::thread::sleep(std::time::Duration::from_secs(2));
    Ok(())
}

fn slide_op(src: &str, dst: &str, page: usize, script: &str, op: &str) -> Result<usize, String> {
    let dst_abs = std::path::absolute(dst).map_err(|e| e.to_string())?;
    open_keynote_doc(src)?;
    let out = run(script, &[dst_abs.to_string_lossy().to_string(), page.to_string()])?;
    if let Some(rest) = out.strip_prefix("ok:") {
        return rest.parse::<usize>().map_err(|e| e.to_string());
    }
    Err(format!("{op} 失败：{out}"))
}

pub fn delete_slide(src: &str, dst: &str, page: usize) -> Result<usize, String> {
    slide_op(src, dst, page, DELETE_SLIDE, "删除页")
}

pub fn duplicate_slide(src: &str, dst: &str, page: usize) -> Result<usize, String> {
    slide_op(src, dst, page, DUPLICATE_SLIDE, "复制页")
}


const TABLE_FILL: &str = r#"
on colorOf(s)
	if s is "" then return missing value
	set AppleScript's text item delimiters to ","
	set parts to text items of s
	set AppleScript's text item delimiters to ""
	return {item 1 of parts as integer, item 2 of parts as integer, item 3 of parts as integer}
end colorOf

on run argv
	set dstPath to item 1 of argv
	set pageNum to (item 2 of argv) as integer
	set tableIdx to (item 3 of argv) as integer
	set hrArg to (item 4 of argv) as integer
	set bodyColor to item 5 of argv
	set headerColor to item 6 of argv
	set footerColor to item 7 of argv
	set hcColor to item 8 of argv
	set bandColor to item 9 of argv
	tell application id "com.apple.Keynote"
		set d to document 1
		set t to table tableIdx of slide pageNum of d
		set nRows to count of rows of t
		set nCols to count of columns of t
		set nHr to header row count of t
		if hrArg > 0 then set nHr to hrArg
		set nFr to footer row count of t
		set nHc to header column count of t
		set bodyCol to my colorOf(bodyColor)
		set headerCol to my colorOf(headerColor)
		set footerCol to my colorOf(footerColor)
		set hcCol to my colorOf(hcColor)
		set bandCol to my colorOf(bandColor)
		if bodyCol is not missing value then
			repeat with r from (nHr + 1) to (nRows - nFr)
				repeat with c from (nHc + 1) to nCols
					set background color of cell c of row r of t to bodyCol
				end repeat
			end repeat
		end if
		if headerCol is not missing value then
			repeat with r from 1 to nHr
				repeat with c from 1 to nCols
					set background color of cell c of row r of t to headerCol
				end repeat
			end repeat
		end if
		if footerCol is not missing value then
			repeat with r from (nRows - nFr + 1) to nRows
				repeat with c from 1 to nCols
					set background color of cell c of row r of t to footerCol
				end repeat
			end repeat
		end if
		if hcCol is not missing value then
			repeat with r from (nHr + 1) to (nRows - nFr)
				repeat with c from 1 to nHc
					set background color of cell c of row r of t to hcCol
				end repeat
			end repeat
		end if
		if bandCol is not missing value then
			repeat with r from (nHr + 1) to (nRows - nFr)
				if ((r - nHr) mod 2) is 0 then
					repeat with c from (nHc + 1) to nCols
						set background color of cell c of row r of t to bandCol
					end repeat
				end if
			end repeat
		end if
		save d in POSIX file dstPath
		close d saving no
		return "ok"
	end tell
end run
"#;

fn table_page_index(src: &str, ident: u64) -> Result<(usize, usize), String> {
    let docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let slides = write::slides(&map);
    for (page, sa) in slides.iter().enumerate() {
        let mut idx = 0usize;
        for r in &sa.owned_drawables {
            let Some((t, b)) = map.get(&r.identifier) else { continue };
            if schema::type_name(*t) == Some("TST.TableInfoArchive") {
                if let Ok(ti) = <tst::TableInfoArchive as prost::Message>::decode(b.as_slice()) {
                    idx += 1;
                    if ti.table_model.identifier == ident {
                        return Ok((page + 1, idx));
                    }
                }
            }
        }
    }
    Err(format!("在页面上找不到表格 {ident}"))
}

fn hex_color(s: &str) -> Result<String, String> {
    let s = s.trim().trim_start_matches('#');
    if s.is_empty() { return Ok(String::new()); }
    if s.len() != 6 { return Err("颜色格式应为 #RRGGBB".into()); }
    let r = u8::from_str_radix(&s[0..2], 16).map_err(|_| "颜色格式错误")?;
    let g = u8::from_str_radix(&s[2..4], 16).map_err(|_| "颜色格式错误")?;
    let b = u8::from_str_radix(&s[4..6], 16).map_err(|_| "颜色格式错误")?;
    Ok(format!("{},{},{}", r as u32 * 65535 / 255, g as u32 * 65535 / 255, b as u32 * 65535 / 255))
}

pub fn set_table_fill(
    src: &str,
    dst: &str,
    ident: u64,
    body: Option<&str>,
    header: Option<&str>,
    footer: Option<&str>,
    header_col: Option<&str>,
    band: Option<&str>,
    header_rows: i64,
) -> Result<(), String> {
    let (page, idx) = table_page_index(src, ident)?;
    let dst_abs = std::path::absolute(dst).map_err(|e| e.to_string())?;
    open_keynote_doc(src)?;
    let h = hex_color(body.unwrap_or(""))?;
    let hd = hex_color(header.unwrap_or(""))?;
    let ft = hex_color(footer.unwrap_or(""))?;
    let hc = hex_color(header_col.unwrap_or(""))?;
    let bd = hex_color(band.unwrap_or(""))?;
    let args = vec![
        dst_abs.to_string_lossy().to_string(),
        page.to_string(),
        idx.to_string(),
        header_rows.to_string(),
        h, hd, ft, hc, bd,
    ];
    let out = run(TABLE_FILL, &args)?;
    if out != "ok" { return Err(format!("设置表格底色失败：{out}")); }
    Ok(())
}


const INSERT_IMAGE_NEW: &str = r#"
on run argv
	set dstPath to item 1 of argv
	set pageNum to (item 2 of argv) as integer
	set imgPath to item 3 of argv
	set xPos to item 4 of argv
	set yPos to item 5 of argv
	set wVal to item 6 of argv
	tell application id "com.apple.Keynote"
		activate
		delay 1
		set d to document 1
		set s to slide pageNum of d
		tell s
			set im to make new image with properties {file:POSIX file imgPath}
		end tell
		if xPos is not "" and yPos is not "" then set position of im to {(xPos as real), (yPos as real)}
		if wVal is not "" then set width of im to (wVal as real)
		set n to count of images of s
		save d in POSIX file dstPath
		close d saving no
		return "ok:" & n
	end tell
end run
"#;

pub fn insert_image(
    src: &str,
    dst: &str,
    page: usize,
    image: &str,
    x: Option<f64>,
    y: Option<f64>,
    width: Option<f64>,
) -> Result<usize, String> {
    let dst_abs = std::path::absolute(dst).map_err(|e| e.to_string())?;
    let img_abs = std::path::absolute(image).map_err(|e| e.to_string())?;
    open_keynote_doc(src)?;
    let args = vec![
        dst_abs.to_string_lossy().to_string(),
        page.to_string(),
        img_abs.to_string_lossy().to_string(),
        x.map(|v| v.to_string()).unwrap_or_default(),
        y.map(|v| v.to_string()).unwrap_or_default(),
        width.map(|v| v.to_string()).unwrap_or_default(),
    ];
    let out = run(INSERT_IMAGE_NEW, &args)?;
    if let Some(rest) = out.strip_prefix("ok:") {
        return rest.parse::<usize>().map_err(|e| e.to_string());
    }
    Err(format!("插入图片失败：{out}"))
}

const EXPORT_PDF: &str = r#"
on run argv
	set inPath to item 1 of argv
	set outPath to item 2 of argv
	set baseName to do shell script "basename " & quoted form of inPath
	tell application id "com.apple.Keynote"
		activate
		delay 1
		-- 关闭同名残留文档，避免 open 返回 -2700
		repeat with x in documents
			try
				if name of x is baseName then close x saving no
			end try
		end repeat
		delay 0.5
		-- 2026-12-08 修复：AppleScript 的 `open POSIX file` 在本机常报 -2700；
		-- 用 `open -a` 走 LaunchServices（实测可靠，见 AppleKeynoteFormatReport.md）
		do shell script "open -a Keynote " & quoted form of inPath
		-- 大文件打开慢，轮询等待文档出现（最多 60 秒）
		-- 注意：这里只等「有文档」，不保证是目标文档；多文档时会导出
		-- `document 1`（可能是旧的）。Rust 侧 export_pdf 用页数防御兜底。
		-- 按路径定位的尝试（3 种写法）在本机 GUI 环境下都匹配不到，见 log。
		set n to 0
		repeat with wait_i from 1 to 60
			delay 1
			try
				set n to count documents
			end try
			if n > 0 then exit repeat
		end repeat
		if n is 0 then error "打开后没有文档（等待 60 秒）：" & baseName
		-- 按文件名定位目标文档（多文档时 document 1 可能不是它——2026-12-05 修复导出错文档）
		set targetDoc to missing value
		repeat with x in documents
			try
				if name of x is baseName then set targetDoc to x
			end try
		end repeat
		if targetDoc is missing value then set targetDoc to document 1
		export targetDoc to POSIX file outPath as PDF
		delay 1
	end tell
	return "ok"
end run
"#;

/// 用 Keynote 导出 PDF（预览/验证用途，不是交付格式）。
pub fn export_pdf(src: &str, dst: &str) -> Result<(), String> {
    // osascript 的工作目录与 shell 不同，必须传绝对路径，否则 open 会失败（-2700）
    let abs_src = std::fs::canonicalize(src).map_err(|e| format!("找不到文件 {src}：{e}"))?;
    let abs_dst = if std::path::Path::new(dst).is_absolute() {
        std::path::PathBuf::from(dst)
    } else {
        std::env::current_dir().map_err(|e| e.to_string())?.join(dst)
    };
    run(EXPORT_PDF, &[abs_src.to_string_lossy().to_string(), abs_dst.to_string_lossy().to_string()])?;

    // 防御（2026-12-04）：EXPORT_PDF 用 `export document 1`，只要 Keynote 里已经有
    // 别的文档打开，就可能把「那份旧文档」导出来，命令却成功返回。
    // 这里核对页数：导出的 PDF 页数必须等于源 .key 的幻灯片数，不等就直接报错，
    // 不让错误的渲染静默污染验证结论（当时两个完全不同的样本导出了同一张 PNG）。
    if let Ok(docs) = crate::write::load_docs(src) {
        let map = crate::write::ident_map(&docs);
        let expected = crate::write::slides(&map).len();
        if expected > 0 {
            let actual = Command::new("pdfinfo")
                .arg(&abs_dst)
                .output()
                .ok()
                .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
                .and_then(|t| parse_pdf_pages(&t));
            guard_pages(expected, actual)?;
        }
    }
    Ok(())
}

/// 导出每页 PNG（先经 PDF，再用 pdftoppm 转图；临时 PDF 自动删除）。
pub fn export_png(src: &str, out_dir: &str, dpi: u32, pages: Option<(u32, u32)>) -> Result<usize, String> {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let tmp = std::env::temp_dir().join(format!("kn_export_{}_{}.pdf", std::process::id(), nanos));
    let tmp_s = tmp.to_string_lossy().to_string();
    export_pdf(src, &tmp_s)?;
    fs::create_dir_all(out_dir).map_err(|e| e.to_string())?;
    let prefix = format!("{out_dir}/slide");
    let mut cmd = Command::new("pdftoppm");
    cmd.args(["-png", "-r", &dpi.to_string()]);
    if let Some((f, l)) = pages {
        cmd.args(["-f", &f.to_string(), "-l", &l.to_string()]);
    }
    let out = cmd.arg(&tmp_s).arg(&prefix)
        .output()
        .map_err(|e| format!("需要 pdftoppm（poppler）：{e}"))?;
    let _ = fs::remove_file(&tmp);
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    let n = fs::read_dir(out_dir)
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok())
        .filter(|e| e.file_name().to_string_lossy().starts_with("slide") && e.file_name().to_string_lossy().ends_with(".png"))
        .count();
    Ok(n)
}

const INSERT_SHAPE: &str = r#"
on run argv
	set pageNum to (item 1 of argv) as integer
	set px to (item 2 of argv) as integer
	set py to (item 3 of argv) as integer
	set pw to (item 4 of argv) as integer
	set ph to (item 5 of argv) as integer
	tell application id "com.apple.Keynote"
		activate
		delay 1
		set d to document 1
		set s to slide pageNum of d
		if pageNum > 1 then
			show s
			delay 1
		end if
		tell s
			set sh to make new shape
			set position of sh to {px, py}
			set width of sh to pw
			set height of sh to ph
		end tell
		return "ok:" & (count of shapes of s)
	end tell
end run
"#;

/// 在指定页插入一个矩形形状。
pub fn insert_shape(
    src: &str,
    dst: &str,
    page: usize,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
) -> Result<usize, String> {
    let src_abs = std::path::absolute(src).map_err(|e| e.to_string())?;
    let dst_abs = std::path::absolute(dst).map_err(|e| e.to_string())?;
    fs::copy(&src_abs, &dst_abs).map_err(|e| e.to_string())?;
    let _ = run(r#"tell application id "com.apple.Keynote" to close every document saving no"#, &[]);
    let _ = Command::new("open")
        .args(["-b", "com.apple.Keynote", &dst_abs.to_string_lossy()])
        .status();
    std::thread::sleep(std::time::Duration::from_secs(3));
    let args = vec![
        page.to_string(), x.to_string(), y.to_string(), w.to_string(), h.to_string(),
    ];
    let out = run(INSERT_SHAPE, &args)?;
    if let Some(rest) = out.strip_prefix("ok:") {
        let _ = run(r#"tell application id "com.apple.Keynote" to save document 1"#, &[]);
        return rest.parse::<usize>().map_err(|e| e.to_string());
    }
    Err(format!("插入形状失败：{out}"))
}

pub fn insert_text(
    src: &str,
    dst: &str,
    page: usize,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    text: &str,
) -> Result<usize, String> {
    let src_abs = std::path::absolute(src).map_err(|e| e.to_string())?;
    let dst_abs = std::path::absolute(dst).map_err(|e| e.to_string())?;
    fs::copy(&src_abs, &dst_abs).map_err(|e| e.to_string())?;
    let _ = run(r#"tell application id "com.apple.Keynote" to close every document saving no"#, &[]);
    let _ = Command::new("open")
        .args(["-b", "com.apple.Keynote", &dst_abs.to_string_lossy()])
        .status();
    std::thread::sleep(std::time::Duration::from_secs(3));
    let args = vec![
        page.to_string(), x.to_string(), y.to_string(), w.to_string(), h.to_string(), text.to_string(),
    ];
    let out = run(INSERT_TEXT, &args)?;
    if let Some(rest) = out.strip_prefix("ok:") {
        let _ = run(r#"tell application id "com.apple.Keynote" to save document 1"#, &[]);
        return rest.parse::<usize>().map_err(|e| e.to_string());
    }
    Err(format!("插入文本框失败：{out}"))
}

const INSERT_TEXT: &str = r#"
on run argv
	set pageNum to (item 1 of argv) as integer
	set px to (item 2 of argv) as integer
	set py to (item 3 of argv) as integer
	set pw to (item 4 of argv) as integer
	set ph to (item 5 of argv) as integer
	set txt to (item 6 of argv) as text
	tell application id "com.apple.Keynote"
		activate
		delay 1
		set d to document 1
		set s to slide pageNum of d
		if pageNum > 1 then
			show s
			delay 1
		end if
		tell s
			make new text item with properties {object text:txt, position:{px, py}, width:pw, height:ph}
		end tell
		return "ok:1"
	end tell
end run
"#;

const INSERT_TABLE: &str = r#"
on run argv
	set pageNum to (item 1 of argv) as integer
	set nRows to (item 2 of argv) as integer
	set nCols to (item 3 of argv) as integer
	set px to (item 4 of argv) as integer
	set py to (item 5 of argv) as integer
	set pw to (item 6 of argv) as integer
	set ph to (item 7 of argv) as integer
	tell application id "com.apple.Keynote"
		activate
		delay 1
		set d to document 1
		set s to slide pageNum of d
		if pageNum > 1 then
			show s
			delay 1
		end if
		tell s
			make new table with properties {row count:nRows, column count:nCols, position:{px, py}, width:pw, height:ph}
		end tell
		return "ok:" & (count of tables of s)
	end tell
end run
"#;

/// 在指定页插入一个表格。
pub fn insert_table(
    src: &str, dst: &str, page: usize,
    rows: i32, cols: i32, x: i32, y: i32, w: i32, h: i32,
) -> Result<usize, String> {
    let src_abs = std::path::absolute(src).map_err(|e| e.to_string())?;
    let dst_abs = std::path::absolute(dst).map_err(|e| e.to_string())?;
    fs::copy(&src_abs, &dst_abs).map_err(|e| e.to_string())?;
    let _ = run(r#"tell application id "com.apple.Keynote" to close every document saving no"#, &[]);
    let _ = Command::new("open")
        .args(["-b", "com.apple.Keynote", &dst_abs.to_string_lossy()])
        .status();
    std::thread::sleep(std::time::Duration::from_secs(3));
    let args = vec![
        page.to_string(), rows.to_string(), cols.to_string(),
        x.to_string(), y.to_string(), w.to_string(), h.to_string(),
    ];
    let out = run(INSERT_TABLE, &args)?;
    if let Some(rest) = out.strip_prefix("ok:") {
        let _ = run(r#"tell application id "com.apple.Keynote" to save document 1"#, &[]);
        return rest.parse::<usize>().map_err(|e| e.to_string());
    }
    Err(format!("插入表格失败：{out}"))
}

const INSERT_CHART: &str = r#"
on run argv
	set pageNum to (item 1 of argv) as integer
	set px to (item 2 of argv) as integer
	set py to (item 3 of argv) as integer
	set pw to (item 4 of argv) as integer
	set ph to (item 5 of argv) as integer
	tell application id "com.apple.Keynote"
		activate
		delay 1
		set d to document 1
		set s to slide pageNum of d
		if pageNum > 1 then
			show s
			delay 1
		end if
		tell s
			set ch to make new chart
			set position of ch to {px, py}
			set width of ch to pw
			set height of ch to ph
		end tell
		return "ok:" & (count of charts of s)
	end tell
end run
"#;

/// 在指定页插入一个图表（默认柱状图，带示例数据）。
pub fn insert_chart(
    src: &str, dst: &str, page: usize,
    x: i32, y: i32, w: i32, h: i32,
) -> Result<usize, String> {
    let src_abs = std::path::absolute(src).map_err(|e| e.to_string())?;
    let dst_abs = std::path::absolute(dst).map_err(|e| e.to_string())?;
    fs::copy(&src_abs, &dst_abs).map_err(|e| e.to_string())?;
    let _ = run(r#"tell application id "com.apple.Keynote" to close every document saving no"#, &[]);
    let _ = Command::new("open")
        .args(["-b", "com.apple.Keynote", &dst_abs.to_string_lossy()])
        .status();
    std::thread::sleep(std::time::Duration::from_secs(3));
    let args = vec![
        page.to_string(), x.to_string(), y.to_string(), w.to_string(), h.to_string(),
    ];
    let out = run(INSERT_CHART, &args)?;
    if let Some(rest) = out.strip_prefix("ok:") {
        let _ = run(r#"tell application id "com.apple.Keynote" to save document 1"#, &[]);
        return rest.parse::<usize>().map_err(|e| e.to_string());
    }
    Err(format!("插入图表失败：{out}"))
}

/// 把位置别名（center / bottom-left 等）换算成坐标。标准幻灯片 1024×768。
pub fn resolve_position(pos: &str, w: i32, h: i32) -> (i32, i32) {
    let (sw, sh) = (1024, 768);
    match pos {
        "center" | "c" => ((sw - w) / 2, (sh - h) / 2),
        "top" | "top-center" => ((sw - w) / 2, 80),
        "bottom" | "bottom-center" => ((sw - w) / 2, sh - h - 60),
        "left" | "left-center" => (60, (sh - h) / 2),
        "right" | "right-center" => (sw - w - 60, (sh - h) / 2),
        "top-left" => (60, 80),
        "top-right" => (sw - w - 60, 80),
        "bottom-left" => (60, sh - h - 60),
        "bottom-right" => (sw - w - 60, sh - h - 60),
        _ => (100, 100),
    }
}

/// 从 `pdfinfo` 输出里取页数。
fn parse_pdf_pages(text: &str) -> Option<usize> {
    text.lines()
        .find(|l| l.starts_with("Pages:"))
        .and_then(|l| l.trim_start_matches("Pages:").trim().parse().ok())
}

/// 核对导出的 PDF 页数与源 .key 的幻灯片数。
///
/// Keynote 的 `export document 1` 在已有其它文档打开时会导出错文件，
/// 命令却成功返回。页数不一致就直接失败，避免错误的渲染静默污染验证结论。
fn guard_pages(expected: usize, actual: Option<usize>) -> Result<(), String> {
    match actual {
        Some(a) if a == expected => Ok(()),
        Some(a) => Err(format!(
            "导出的 PDF 页数 {a} 与源文件幻灯片数 {expected} 不一致——Keynote 很可能\
             导出了当前打开的另一份文档。请先关闭 Keynote 里的其它文档后重试。"
        )),
        None => Err("无法读取导出 PDF 的页数（pdfinfo 失败）".to_string()),
    }
}

#[cfg(test)]
mod export_guard_tests {
    use super::{guard_pages, parse_pdf_pages};

    #[test]
    fn parse_pages_line() {
        let info = "Producer:          Keynote\nPages:           12\nEncrypted:       no\n";
        assert_eq!(parse_pdf_pages(info), Some(12));
    }

    #[test]
    fn parse_pages_missing() {
        assert_eq!(parse_pdf_pages("Producer: Keynote\n"), None);
    }

    #[test]
    fn guard_accepts_match() {
        assert!(guard_pages(12, Some(12)).is_ok());
    }

    #[test]
    fn guard_rejects_mismatch() {
        let e = guard_pages(12, Some(1)).unwrap_err();
        assert!(e.contains("12") && e.contains("1"), "{e}");
    }

    #[test]
    fn guard_rejects_unknown() {
        assert!(guard_pages(3, None).is_err());
    }
}
