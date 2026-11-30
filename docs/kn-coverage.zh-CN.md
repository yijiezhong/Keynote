# kn 4.0 覆盖率审计

> 对照 Keynote.app 内 207 个检查器导出 + 当前 110+ 条命令
>
> 最近更新：2026-12-01（表格标题/页码位置/首字下沉已补）

## 当前进度摘要

| 对象/域 | 状态 | 说明 |
|---|---|---|
| 文本 | 90% | 字符/段落/分栏/列表/制表位/首字下沉齐全；竖排未做（已验证会崩溃） |
| 形状 | 80% | 填充(纯色/渐变/无)/描边/阴影/倒影/透明度/几何/路径顶点；合并拆分、图像填充未做 |
| 图像 | 75% | 几何/透明度/边框/阴影/8 项调整/矩形遮罩；画廊、即时 Alpha 未做 |
| 表格 | 65% | 结构/表头表尾/行高列宽/交替行色/文字样式/单元格填充/标题显隐；逐格数字格式、条件高亮、排序、公式未做 |
| 图表 | 35% | 类型/系列方向/图例框/批量数据；轴/标签/系列样式/3D 未做 |
| 幻灯片 | 78% | 背景(纯色/渐变/无)/占位符显隐/跳过/版式切换/页码位置；页面边框未做 |
| 文档 | 70% | 尺寸/页码/循环/自动播放/语言；主题切换、作者信息未做 |
| 动画/转场 | 60% | 构建效果/时长/延迟/方向；构件顺序/路径动画未做 |
| 链接/批注 | 70% | 链接四类目标；批注仅改已有，新建未做 |
| 对象通用 | 90% | 锁定/纵横比/无障碍/题注显隐/翻转 |
| 母版 | 40% | 列举 + 背景修改；新建版式未做 |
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

**结论**：类型/方向/图例框；轴/系列样式/标签/3D 未做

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

**结论**：字号/字体/颜色/粗斜/下划线/删除线/基线/字距/大小写/描边/对齐/行距/缩进/分栏/列表；制表位、首字下沉、竖排未做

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

**结论**：结构/表头表尾/行高列宽/交替行色；单元格数字格式/条件高亮/排序/公式未做

