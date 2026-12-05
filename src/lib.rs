//! kn 库：Keynote `.key` 的 IWA/protobuf 读写、反射内核与对象寻址。
//!
//! bin 只做参数分发；所有可复用逻辑在这里，便于 `tests/` 独立测试。
//!
//! 注：prost 生成的类型动辄几十个字段，习惯先 `Default::default()` 再逐个赋值
//! （直接在初始化器里写全反而更难读）。这是风格问题不是缺陷，故统一允许该 lint。
#![allow(clippy::field_reassign_with_default)]
//! 几何/样式/批量命令的参数本来就有 8-10 个（x/y/w/h、颜色、透明度、样式标识…），
//! 硬拆成结构体反而让调用点更啰嗦，故统一允许该 lint。
#![allow(clippy::too_many_arguments)]
pub mod animcmd;
pub mod annotcmd;
pub mod apple;
pub mod audit;
pub mod batch;
pub mod build;
pub mod chart;
pub mod chartcmd;
pub mod doccmd;
pub mod dumpcmd;
pub mod gallery;
pub mod check;
pub mod color;
pub mod inspect2;
pub mod imagecmd;
pub mod iwa;
pub mod layoutcmd;
pub mod legacy;
pub mod media;
pub mod mediacmd;
pub mod object;
pub mod objcmd;
pub mod propcmd;
pub mod reflect;
pub mod schema;
pub mod shape;
pub mod fieldmap;
pub mod shapecmd;
pub mod slide;
pub mod slidecmd;
pub mod style;
pub mod table;
pub mod tablecmd;
pub mod textcmd;
pub mod themecmd;
pub mod textstyle;
pub mod write;

macro_rules! pb_mod {
    ($name:ident, $file:literal) => {
        pub mod $name {
            include!(concat!(env!("OUT_DIR"), "/", $file));
        }
    };
}
pb_mod!(kn, "kn.rs");
pb_mod!(tsa, "tsa.rs");
pb_mod!(tsce, "tsce.rs");
// TSCH 一个 package 被拆成多个文件，prost 用 super::X 引用同 package 的类型，
// 所以 generated / pre_uff 必须是 tsch 的子模块
pub mod tsch {
    include!(concat!(env!("OUT_DIR"), "/tsch.rs"));
    pub mod generated {
        include!(concat!(env!("OUT_DIR"), "/tsch.generated.rs"));
    }
    pub mod pre_uff {
        include!(concat!(env!("OUT_DIR"), "/tsch.pre_uff.rs"));
    }
}
pb_mod!(tsck, "tsck.rs");
pb_mod!(tsd, "tsd.rs");
pb_mod!(tsdsos, "tsdsos.rs");
pb_mod!(tsk, "tsk.rs");
pb_mod!(tsp, "tsp.rs");
pb_mod!(tss, "tss.rs");
pb_mod!(tsssos, "tsssos.rs");
pb_mod!(tst, "tst.rs");
pb_mod!(tswp, "tswp.rs");
pb_mod!(tswpsos, "tswpsos.rs");
