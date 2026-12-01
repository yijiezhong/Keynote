//! 版式（母版）新建：复制现有版式并改名，挂进主题模板列表。
use prost::Message;

use crate::kn;
use crate::textcmd::max_ident;
use crate::write;

/// 新建版式：复制 `from`（默认第一个版式）为 `name`。
pub fn add_layout(src: &str, dst: &str, name: &str, from: Option<&str>) -> Result<u64, String> {
    let mut docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);

    let mut theme_loc = None;
    for (id, (t, _)) in &map {
        if crate::schema::type_name(*t) == Some("KN.ThemeArchive") {
            theme_loc = Some(*id);
            break;
        }
    }
    let theme_id = theme_loc.ok_or("找不到 ThemeArchive")?;
    let (tdi, tsi, toi) = write::find_object(&docs, theme_id, "").ok_or("找不到主题对象")?;
    let mut theme = <kn::ThemeArchive as Message>::decode(docs[tdi].segs[tsi].objs[toi].as_slice())
        .map_err(|e| e.to_string())?;

    // 选源版式
    let mut source = None;
    for r in &theme.templates {
        let Some((_, nb)) = map.get(&r.identifier) else { continue };
        let Ok(node) = <kn::SlideNodeArchive as Message>::decode(nb.as_slice()) else { continue };
        let Some(sr) = node.slide.as_ref() else { continue };
        let Some((_, sb)) = map.get(&sr.identifier) else { continue };
        let sa = <kn::SlideArchive as Message>::decode(sb.as_slice()).map_err(|e| e.to_string())?;
        let sname = sa.name.clone().unwrap_or_default();
        if sa.name.as_deref() == from || from.is_none() {
            if from.is_none() && !sname.contains("空白") && source.is_some() { continue }
            source = Some((r.identifier, sr.identifier, sa));
            if from.is_some() { break }
        }
    }
    let (src_node_id, src_slide_id, mut sa) = source.ok_or("找不到可复制的版式")?;
    if sa.name.as_deref() == Some(name) {
        return Err(format!("版式「{name}」已存在"));
    }

    // 找源节点原始字节
    let (ndi, nsi, noi) = write::find_object(&docs, src_node_id, "").ok_or("找不到版式节点")?;
    let mut node = <kn::SlideNodeArchive as Message>::decode(docs[ndi].segs[nsi].objs[noi].as_slice())
        .map_err(|e| e.to_string())?;
    let node_tpl = docs[ndi].segs[nsi].clone();
    let slide_tpl = docs[ndi].segs[nsi].clone();
    let _ = slide_tpl;

    // 新 ident
    let new_slide_id = max_ident(&docs) + 1;
    let new_node_id = new_slide_id + 1;
    sa.name = Some(name.to_string());
    let slide_bytes = sa.encode_to_vec();
    let slide_type = {
        let (_, raw) = map.get(&src_slide_id).ok_or("找不到源版式 slide")?;
        let _ = raw;
        // 复用源 slide 的类型 id
        let (t, _) = map.get(&src_slide_id).ok_or("找不到源版式 slide")?;
        *t
    };
    crate::textcmd::append_object(&mut docs, ndi, slide_type, slide_bytes, new_slide_id, Some(&node_tpl));

    // 复制节点，指向新 slide
    node.slide = Some(crate::tsp::Reference { identifier: new_slide_id, ..Default::default() });
    let node_bytes = node.encode_to_vec();
    let node_type = {
        let t = docs[ndi].segs[nsi].meta[noi].0;
        t
    };
    crate::textcmd::append_object(&mut docs, ndi, node_type, node_bytes, new_node_id, Some(&node_tpl));

    // 挂进主题模板列表
    theme.templates.push(crate::tsp::Reference { identifier: new_node_id, ..Default::default() });
    let (tdi2, tsi2, toi2) = write::find_object(&docs, theme_id, "").ok_or("找不到主题对象")?;
    docs[tdi2].segs[tsi2].objs[toi2] = theme.encode_to_vec();

    write::save_docs(src, dst, &docs)?;
    Ok(new_node_id)
}
