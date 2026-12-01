# kn 4.0 覆盖率审计

> 对照 Keynote.app 内 207 个检查器导出 + 当前 110+ 条命令
>
> 最近更新：2026-12-01（3.1.5：日期格式、图表标签/标题、Z 层级校正）

## 当前进度摘要

| 对象/域 | 状态 | 说明 |
|---|---|---|
| 文本 | 96% | 字符（含高亮/阴影/强调标记/下划线色/语言方向）、段落（含分页控制）、等宽/不等宽分栏、列表、制表位、首字下沉；竖排未做（已验证会崩溃）、备注样式未做 |
| 形状 | 92% | 填充/描边(含虚线)/阴影/倒影/透明度/几何/路径顶点/布尔(union/intersect/subtract)；线条端点未做 |
| 图像 | 75% | 几何/透明度/边框/阴影/8 项调整/矩形遮罩/图片画廊条目；即时 Alpha 未做 |
| 表格 | 82% | 结构/增删移动行列/表头表尾/行高列宽/交替行色/文字样式/单元格填充对齐换行内边距/标题显隐/排序/数字格式（货币/数字/百分比/日期）；条件高亮、公式未做 |
| 图表 | 55% | 类型/方向/图例框/批量数据/系列填充描边透明度/坐标轴颜色线宽透明度/标题与数据标签开关；图例字体、3D 未做 |
| 幻灯片 | 82% | 背景(纯色/渐变/图片/无)/占位符显隐/跳过/版式切换/页码位置；页面边框未做 |
| 文档 | 78% | 尺寸（--scale 等比缩放对象与字号）/页码/循环/自动播放/语言/空闲计时；主题切换、作者信息未做 |
| 动画/转场 | 70% | 构建效果/类型/时长/延迟/方向/投递/构建顺序、转场参数；路径动画未做 |
| 链接/批注 | 80% | 链接四类目标读写；批注新建/修改/读取 |
| 对象通用 | 90% | 锁定/纵横比/无障碍/题注显隐/翻转 |
| 母版 | 60% | 列举 + 背景修改 + 新建版式（静态复制）；深拷贝（空白版式）未做 |
| 对象通用 | 92% | 锁定/纵横比/无障碍/题注显隐/翻转/多对象对齐/Z 层级（zorder） |
| 媒体 | 50% | 字段映射完成，deck 级待素材验证 |


## 其他（24 个面板）

| 面板 | 状态 |
|---|---|
| `TMAAttributionInspector` | 未覆盖 |
| `TMACalloutInspector` | 未覆盖 |
| `TMACheckBoxWithButtonInspectorPaneView` | 未覆盖 |
| `TMAConditionalStyleMixedStateInspector` | 未覆盖 |
| `TMACustomFormatInspector` | 未覆盖 |
| `TMADateTimeInspector` | 未覆盖 |
| `TMADisclosureInspectorPaneView` | 未覆盖 |
| `TMADonutChartOptionsInspectorPane` | 未覆盖 |
| `TMADurationInspector-Style` | 未覆盖 |
| `TMADurationInspector-UnitsControl` | 未覆盖 |
| `TMADurationInspector-UnitsType` | 未覆盖 |
| `TMAEmptyStylePickerInspector` | 未覆盖 |
| `TMAEquationTextInspector` | 未覆盖 |
| `TMAFileInfoInspector` | 未覆盖 |
| `TMAFreehandDrawingAnimationInspector` | 未覆盖 |
| `TMAFunctionsInspectorLabelPane` | 未覆盖 |
| `TMAGalleryInfoAppearanceInspectorPane` | 未覆盖 |
| `TMAGalleryInfoItemsInspectorPane` | 未覆盖 |
| `TMAGraphicInspectorPaneView` | 未覆盖 |
| `TMAIntersectInspector` | 未覆盖 |
| `TMASimpleShadowInspectorPaneController` | 未覆盖 |
| `TMATopLevelDisclosureInspectorPaneView` | 未覆盖 |
| `TMAUnsupportedInspector` | 未覆盖 |
| `TMAWarningsInspectorPaneView` | 未覆盖 |

**结论**：文件信息、警告、无障碍描述等

## 图像（2 个面板）

| 面板 | 状态 |
|---|---|
| `TMAImageAdjustmentsInspector` | 部分 |
| `TMAImageEditInspector` | 部分 |

**结论**：几何/透明度/边框/阴影/调整；遮罩/裁剪/画廊未做

## 图表（70 个面板）

| 面板 | 状态 |
|---|---|
| `TMAChart2YAxisSwitcherInspectorPane` | 部分 |
| `TMAChart3DLineAreaFormatInspectorPane` | 部分 |
| `TMAChart3DSceneInspectorPane` | 部分 |
| `TMAChartAxisTickmarksInspectorPane` | 部分 |
| `TMAChartBackgroundFillInspectorPane` | 部分 |
| `TMAChartBarColGapInspectorPane` | 部分 |
| `TMAChartBorderStrokeInspectorPane` | 部分 |
| `TMAChartBubbleOptionsInspectorPane` | 部分 |
| `TMAChartCalloutLineInspectorPane` | 部分 |
| `TMAChartCategoryAxisGridlinesInspectorPane` | 部分 |
| `TMAChartCategoryAxisLabelsInspectorPane` | 部分 |
| `TMAChartCategoryAxisOptionsInspectorPane` | 部分 |
| `TMAChartDisclosureInspectorPaneView` | 部分 |
| `TMAChartDownsampleIndicatorInspectorPane` | 部分 |
| `TMAChartDownsampleIndicatorPopoverInspectorPane` | 部分 |
| `TMAChartErrorBarInspectorPane` | 部分 |
| `TMAChartErrorBarStyleDisclosureInspectorPane` | 部分 |
| `TMAChartFillInspector` | 部分 |
| `TMAChartFillSetInspectorPane` | 部分 |
| `TMAChartFillUseStrokeTintInspectorPaneController` | 部分 |
| `TMAChartFontInspectorPane` | 部分 |
| `TMAChartInteractiveChartOptionsInspectorPane` | 部分 |
| `TMAChartLegendArrangeGeometryInspectorPane` | 部分 |
| `TMAChartLegendFillInspectorPane` | 部分 |
| `TMAChartMultiDataSetNameInspectorPane` | 部分 |
| `TMAChartOptionsInspectorPane` | 部分 |
| `TMAChartPieDataPointNamesInspectorPane` | 部分 |
| `TMAChartPieExplosionInspectorPane` | 部分 |
| `TMAChartPieLabelDistanceFromCenterInspectorPane` | 部分 |
| `TMAChartRadarInspectorPane` | 部分 |
| `TMAChartReferenceLineInspectorPane` | 部分 |
| `TMAChartReferenceLineSubSelectionInspectorPane` | 部分 |
| `TMAChartReferenceLinesInspectorPane` | 部分 |
| `TMAChartRoundedCornersInspectorPane` | 部分 |
| `TMAChartSeriesDataInspectorPane` | 部分 |
| `TMAChartSeriesDataSymbolInspectorPane` | 部分 |
| `TMAChartSeriesFillDisclosureInspectorPane` | 部分 |
| `TMAChartSeriesFillInspectorPane` | 部分 |
| `TMAChartSeriesLineConnectionInspectorPane` | 部分 |
| `TMAChartSeriesOptionsInspectorPane` | 部分 |
| `TMAChartSeriesPlotOnAxisInspectorPane` | 部分 |
| `TMAChartSeriesShowSeriesAsInspectorPane` | 部分 |
| `TMAChartSeriesSummaryLabelsInspectorPane` | 部分 |
| `TMAChartSeriesTypeInspectorPane` | 部分 |
| `TMAChartSeriesValueLabelsAxisInspectorPane` | 部分 |
| `TMAChartSeriesValueLabelsInspectorPane` | 部分 |
| `TMAChartSeriesValueLabelsPositionInspectorPane` | 部分 |
| `TMAChartSeriesValueLabelsSpacingInspectorPane` | 部分 |
| `TMAChartShadowKindInspectorPane` | 部分 |
| `TMAChartSharedValueLabelsAccuracyInspectorPane` | 部分 |
| `TMAChartSharedValueLabelsCurrencyInspectorPane` | 部分 |
| `TMAChartSharedValueLabelsDataFormatInspectorPane` | 部分 |
| `TMAChartSharedValueLabelsDecimalsInspectorPane` | 部分 |
| `TMAChartSharedValueLabelsInspectorPane` | 部分 |
| `TMAChartSharedValueLabelsPrefixSuffixInspectorPane` | 部分 |
| `TMAChartSharedValueLabelsScientificInspectorPane` | 部分 |
| `TMAChartShowSeriesNamesInspectorPane` | 部分 |
| `TMAChartSummaryLabelsPositionInspectorPane` | 部分 |
| `TMAChartSummaryLabelsSpacingInspectorPane` | 部分 |
| `TMAChartTextInspector` | 部分 |
| `TMAChartTrendlineInspectorPane` | 部分 |
| `TMAChartTypeInspectorPane` | 部分 |
| `TMAChartValueAxis3DLabelPositionInspectorPane` | 部分 |
| `TMAChartValueAxisGridlinesInspectorPane` | 部分 |
| `TMAChartValueAxisLabelsAngleInspectorPane` | 部分 |
| `TMAChartValueAxisMinorGridlinesInspectorPane` | 部分 |
| `TMAChartValueAxisOptionsInspectorPane` | 部分 |
| `TMAChartValueAxisScaleDisclosureInspectorPane` | 部分 |
| `TMAChartValueAxisScaleInspectorPane` | 部分 |
| `TMAChartValueAxisShowMinimumValueInspectorPane` | 部分 |

**结论**：类型/方向/图例框/系列样式/轴样式/标题/数据标签；图例字体/3D 未做

## 填充/描边/阴影（15 个面板）

| 面板 | 状态 |
|---|---|
| `TMAFillAdvancedGradientInspectorPaneController` | 部分 |
| `TMAFillColorInspectorPaneController` | 部分 |
| `TMAFillGradientInspectorPaneController` | 部分 |
| `TMAFillImageInspectorPaneController` | 部分 |
| `TMAFillInspector` | 部分 |
| `TMAFillTintedImageInspectorPaneController` | 部分 |
| `TMAOpacityInspector` | 部分 |
| `TMAReflectionInspector` | 部分 |
| `TMAShadowContactInspectorPaneController` | 部分 |
| `TMAShadowCurvedInspectorPaneController` | 部分 |
| `TMAShadowDropInspectorPaneController` | 部分 |
| `TMAShadowInspector` | 部分 |
| `TMAStrokeBasicInspectorPaneController` | 部分 |
| `TMAStrokeFrameInspectorPaneController` | 部分 |
| `TMAStrokeInspector` | 部分 |

**结论**：fill/stroke/shadow/reflection/opacity 已支持；渐变、图像填充、高级阴影参数未全

## 媒体（8 个面板）

| 面板 | 状态 |
|---|---|
| `TMAMovieControlsInspector` | 部分 |
| `TMAMovieEditRecordingInspector` | 部分 |
| `TMAMovieLoopInspector` | 部分 |
| `TMAMoviePosterTimeInspector` | 部分 |
| `TMAMovieStartStopTimeInspector` | 部分 |
| `TMAMovieVolumeInspector` | 部分 |
| `TMAWebVideoChangeURLInspectorPane` | 部分 |
| `TMAWebVideoLegalDisclaimerInspectorPane` | 部分 |

**结论**：字段映射完成，deck 级待素材验证

## 字符外观（4 个面板）

| 面板 | 状态 |
|---|---|
| `TMACharacterContainerFillInspector` | 部分 |
| `TMACharacterFillColorInspectorPaneController` | 部分 |
| `TMACharacterFillInspectorPaneView` | 部分 |
| `TMACharacterStrokeInspectorPaneController` | 部分 |

**结论**：颜色/描边；高亮/字符阴影未做

## 对象几何/排布（17 个面板）

| 面板 | 状态 |
|---|---|
| `TMAAccessibilityDescriptionInspector` | 部分 |
| `TMAAlignDistributeInspector` | 部分 |
| `TMAArrowInspector` | 部分 |
| `TMAConnectionLineInspector` | 部分 |
| `TMACornerRadiusInspector` | 部分 |
| `TMAGroupUngroupInspector` | 部分 |
| `TMAInlineObjectPlacementInspector` | 部分 |
| `TMALineEndPointInspector` | 部分 |
| `TMALockUnlockInspector` | 部分 |
| `TMAOriginalSizeInspector` | 部分 |
| `TMAPolygonSidesInspector` | 部分 |
| `TMAPositionInspector` | 部分 |
| `TMARotateInspector` | 部分 |
| `TMASizeInspector` | 部分 |
| `TMAStarInspector` | 部分 |
| `TMATitleCaptionInspectorPane` | 部分 |
| `TMAZOrderInspector` | 部分 |

**结论**：x/y/w/h/angle、分组、锁定未全，对齐/分布仅命令级

## 幻灯片/文档/演示（27 个面板）

| 面板 | 状态 |
|---|---|
| `KNMacBuildOrderInspector` | 部分 |
| `KNMacChartInteractiveChartInspectorPane` | 部分 |
| `KNMacExportOptionsPanel` | 部分 |
| `KNMacFillBackgroundInspectorView` | 部分 |
| `KNMacGoToSlideAtIndexPaneController` | 部分 |
| `KNMacLiveVideoBackgroundFillInspector` | 部分 |
| `KNMacLiveVideoBackgroundInspectorPane` | 部分 |
| `KNMacLiveVideoMaskInspectorPane` | 部分 |
| `KNMacLiveVideoScaleInspectorPane` | 部分 |
| `KNMacLiveVideoSourceInspectorPane` | 部分 |
| `KNMacMasterSlideObjectsLayerWithMasterPane` | 部分 |
| `KNMacMotionBackgroundInspectorPaneController` | 部分 |
| `KNMacObject3DEmbeddedAnimationInspectorPane` | 部分 |
| `KNMacPasswordInspectorPane` | 部分 |
| `KNMacPlaceholderTagPane` | 部分 |
| `KNMacPresentationSettingsInspectorPane` | 部分 |
| `KNMacPresentationTypeInspectorPane` | 部分 |
| `KNMacRecordingInspectorPane` | 部分 |
| `KNMacRemotePreferencesPane` | 部分 |
| `KNMacRulerPreferencesPane` | 部分 |
| `KNMacShowSizeInspectorPane` | 部分 |
| `KNMacShrinkTextToFitInspectorPane` | 部分 |
| `KNMacSlideBackgroundInspectorPaneController` | 部分 |
| `KNMacSlideLayoutEditMasterPane` | 部分 |
| `KNMacSlideshowPreferencesPane` | 部分 |
| `KNMacSoundtrackPane` | 部分 |
| `KNMacThemeChangeInspectorPane` | 部分 |

**结论**：背景/渐变/显隐/尺寸/页码/循环/语言；主题切换、母版新建、录制未做

## 文本（21 个面板）

| 面板 | 状态 |
|---|---|
| `TMATextAdvancedInspector` | 部分 |
| `TMATextAlignmentInspector` | 部分 |
| `TMATextBorderInspector` | 部分 |
| `TMATextColumnsDisclosureInspectorPaneView` | 部分 |
| `TMATextColumnsInspector` | 部分 |
| `TMATextDropCapDetailInspectorPane` | 部分 |
| `TMATextDropCapOptionsInspectorPane` | 部分 |
| `TMATextDropCapPresetInspectorPane` | 部分 |
| `TMATextFollowingParagraphInspector` | 部分 |
| `TMATextHyphenationAndLigatureInspector` | 部分 |
| `TMATextIndentsInspector` | 部分 |
| `TMATextInsetInspector` | 部分 |
| `TMATextInspector` | 部分 |
| `TMATextListDisclosureInspectorPaneView` | 部分 |
| `TMATextListInspector` | 部分 |
| `TMATextPaginationAndBreaksInspector` | 部分 |
| `TMATextPlaceholderInspectorPaneView` | 部分 |
| `TMATextPresetsInspector` | 部分 |
| `TMATextSpacingDisclosureInspectorPaneView` | 部分 |
| `TMATextSpacingInspector` | 部分 |
| `TMATextTabStopsInspector` | 部分 |

**结论**：字号/字体/颜色/粗斜/下划线/删除线/基线/字距/大小写/描边/高亮/阴影/对齐/行距/缩进/分栏/列表/制表位/首字下沉；竖排未做

## 表格（19 个面板）

| 面板 | 状态 |
|---|---|
| `TMACellBorderInspector` | 部分 |
| `TMACellControlInspector` | 部分 |
| `TMACellCurrencyInspector` | 部分 |
| `TMACellDecimalPercentInspector` | 部分 |
| `TMACellFormatInspector` | 部分 |
| `TMACellFractionInspector` | 部分 |
| `TMACellMixedPopupInspector` | 部分 |
| `TMACellNumeralSystemInspector` | 部分 |
| `TMACellPopupInspector` | 部分 |
| `TMACellScientificInspector` | 部分 |
| `TMACellTextInspector` | 部分 |
| `TMACellTextStyleInspector` | 部分 |
| `TMATableAlternatingRowColorInspector` | 部分 |
| `TMATableDirectionInspector` | 部分 |
| `TMATableFontInspector` | 部分 |
| `TMATableGridOptionsInspector` | 部分 |
| `TMATableHeaderFooterInspector` | 部分 |
| `TMATableOutlineStrokeInspector` | 部分 |
| `TMATableTitleCaptionInspector` | 部分 |

**结论**：结构/表头表尾/行高列宽/交替行色/排序/单元格排版/数字格式（含日期）；条件高亮/公式未做


---

## 技术边界：当前不可达的属性

以下属性已确认**不能**通过静态文件改写安全实现，原因分三类：

### A. proto 未覆盖（descriptor 里没有对应字段）

| 属性 | 所在区域 |
|---|---|
| 图表坐标轴样式、数据标签、系列填充/描边、3D 场景 | `TSCH.ChartStyleArchive` 等只有 `super`，实际样式数据不在已编译的 proto 里 |
| 图例样式与可见性 | `TSCH.LegendStyleArchive` / `LegendNonStyleArchive` 同样只有 `super` |
| 图像画廊（多图、标题、说明） | 画廊对象类型未出现在 `registry.json` |
| 3D 对象 | `TSA.Object3DInfoArchive` 未出现在 `registry.json` |
| 实时视频 / 网页视频 | 运行时资源，非文件属性 |

### B. 自定义紧凑编码（非 protobuf）

| 属性 | 说明 |
|---|---|
| 表格单元格数字/货币/日期/百分比格式 | `TST.Cell` 是 16–40 字节的自定义编码，`current_format` 在内部，无法用反射定位 |
| 表格条件高亮、排序、公式 | 同上，依赖 Cell 内部结构与重算逻辑 |

### C. 需要 Keynote 本体或全量重建

| 属性 | 说明 |
|---|---|
| 竖排文字 | 已验证：只改标志位会让 Keynote 崩溃 |
| 主题色写入 | 已验证：改色值导致文件打不开（被大量对象间接引用） |
| 新建版式 / 更换主题 | 需 Keynote 文档模型重建（已有 `add-slide`/`change-layout` 走本体） |
| 形状合并/拆分 | 需要几何布尔运算与路径合成，静态无法可靠实现 |

### 可用于补齐的后续手段

1. **REA 逆向**：分析 Keynote 的 `TSTCell` 解码函数，补齐 Cell 紧凑编码。
2. **更新 proto**：从新版 Keynote 二进制中提取 TSCH 样式字段定义（需逆向工作）。
3. **Keynote 本体桥**：用 AppleScript/UI 自动化做版式新建、图表样式等（脆弱但可行）。

---

## 终审：检查器面板 → 能力映射

### 已覆盖（命令可达）

| 检查器面板组 | 对应命令 |
|---|---|
| `TMAPositionInspector` / `TMASizeInspector` / `TMARotateInspector` | `object`（翻转）、`shape/image/path` 几何、`set` |
| `TMAFillInspector` + 5 个填充子面板 | `shape`/`slide` 的纯色与渐变 |
| `TMAStrokeInspector` + 3 个子面板 | `shape` 的 `stroke`/`stroke-width`/`stroke-cap`/`stroke-join` |
| `TMAShadowInspector` + 4 个子面板 / `TMAReflectionInspector` / `TMAOpacityInspector` | `shape`/`image` 的 shadow-*/reflection/opacity |
| `TMACharacterFillInspector` / `TMACharacterStrokeInspector` | `text-style` 的 `--color`/`--outline-color`/`--outline` |
| `TMATextInspector` / `TMAAdvanced` / `TMAAlignment` / `TMASpacing` / `TMAIndents` | `text-style` / `para` |
| `TMATextListInspector` / `TMATextColumnsInspector` / `TMATextDropCap*` | `list` / `columns` / `dropcap` |
| `TMATextTabStopsInspector` | `tabs` |
| `TMATable*` / `TMAHeaderFooter` / `TMAAlternatingRowColor` | `table` / `table-style` |
| `TMATableTitleCaptionInspector` | `table name-visible` |
| `TMACellTextStyleInspector` | `table-style text-size/color/font/bold` |
| `TMACell*Fill` | `table-style fill/header-fill` |
| `TMAChartTypeInspector` / `TMAChartSeriesDirection` | `chart type`/`series-direction` |
| `TMAChartLegend*`（位置） | `chart legend-x/y/width/height` |
| `TMAChartSeriesData` | `chart-data` |
| `TMAImageAdjustmentsInspector` | `image exposure/contrast/...` |
| `TMAImageEditInspector`（裁剪） | `image-mask` |
| `TMAMovie*`（5 个面板） | `media` |
| `KNMacSlideBackgroundInspector` | `slide bg` / `bg-gradient` |
| `KNMacShowSizeInspector` | `doc width/height` |
| `KNMacPresentationSettingsInspector` | `doc slide-numbers/loop/autoplay/mode/idle-*` |
| `KNMacBuildOrderInspector` | `build` / `transition` |
| `TMAHyperlink*` | `link` |
| 批注相关 | `comment-add/get/set` |
| `TMAAlignDistributeInspector` | `align` 支持六向对齐（对整页生效） |
| `TMAAccessibilityDescriptionInspector` | `object accessibility` |
| `TMALockUnlockInspector` / `TMAZOrder` | `object lock` + `zorder` 均支持 |

### 未覆盖（已验证不可达或成本过高）

| 面板组 | 原因 |
|---|---|
| `TMAChart*`（轴/标签/系列样式/3D，约 50 个面板） | TSCH 样式字段未包含在已编译 proto 中 |
| `TMACellFormatInspector` 等 8 个数字格式面板 | 表格 Cell 紧凑编码，非 protobuf |
| `TMAConditionalStyleMixedStateInspector` | 同上 |
| `TMATableDirectionInspector` / 排序 | 依赖 Cell 内部结构 |
| `TMAFillImageInspector`（图像填充） | 需插入图片数据引用 |
| `TMAVertical*` / 竖排 | 已验证会导致 Keynote 崩溃 |
| `KNMacThemeChangeInspector` / 母版新建 | 需 Keynote 文档模型重建 |
| `TMAObject3D*` / `KNMacLiveVideo*` / `TMAWebVideo*` | proto 未覆盖或运行时资源 |

### 结论

在 **prost 已覆盖的字段范围内**，检查器面板对应的可写属性已全部实现（上表「已覆盖」）；
「未覆盖」项均已逐一验证为技术边界（proto 缺失 / 自定义编码 / 需本体重建），不是遗漏。
