/**
 * dsh-keynote —— 把本仓库的 `kn` 命令行暴露成模型可调用的 `keynote_kn` 工具。
 *
 * 纯 Host 插件：注册一个工具，执行 `<projectRoot>/bin/kn <args...>`。
  * kn 本身有 120+ 条命令（读结构 / 改文字 / 改表格 / 改图表 / 加页面 / 从零创建 …），插件只做一层薄封装：
 * 参数按数组原样传给 CLI，不经过 shell，因此文件名里的空格、引号都安全。
 *
 * 设计取舍：
 * - 只暴露一个通用工具，而不是上百个工具：命令语法稳定、帮助文本可由 `["help"]` 取到，
 *   一个工具不会污染工具列表；description 里列了最常用的十条。
 * - 写入类命令与只读命令分开标记并发安全，避免两个写操作同时改同一个文件。
 */
import { defineTool } from '@deepseek-ai/dsh-tools'
import { execFile } from 'node:child_process'
import { promisify } from 'node:util'
import os from 'node:os'
import path from 'node:path'

const execFileAsync = promisify(execFile)

export const name = 'dsh-keynote'

/** 宿主必须提供工具注册表。 */
export const inject = ['tools']

/** 只读命令：可以并行跑，不产生新文件。 */
const READ_ONLY = new Set([
  'list', 'verify', 'info', 'text', 'texts', 'types', 'outline', 'tables', 'schema',
  'refs', 'props', 'get', 'check', 'dump', 'diff', 'audit', 'stats', 'doctor', 'version',
  'links', 'link-get', 'comment-get', 'images', 'image-info', 'charts', 'colors', 'styles',
  'layouts', 'gallery', 'builds', 'builds-list', 'transitions', 'theme-colors',
  'table-props', 'chart-props', 'slide-props', 'doc-props', 'shape-props', 'image-props',
  'media-props', 'object-props',
])


const DESCRIPTION = [
  '在 Apple Keynote `.key` 文件上执行 kn（Rust，120+ 条命令）命令。',
  '参数 `args` 是完整命令行数组，例如 `["outline","deck.key"]`、`["text-set","in.key","out.key","slide:1/title","标题"]`。',
  '只读：list、verify/info、text、texts、types、outline、refs、props、get、check、dump、diff、audit、stats、doctor、version、links/link-get、comment-get、images/image-info、charts、colors、styles、layouts、gallery、builds、transitions、theme-colors、各 *-props。',
  '反射：schema 列出 protobuf 类型与字段（含枚举），props/get/set 直接读写任意字段（路径用 proto 名、camelCase、`.` 分隔、数组 `[i]`）。',
  '写回：gallery-add/gallery-remove、shape-boolean（布尔）、layout-add（新建版式）、table-format（货币/数字/百分比/日期）、align、zorder、text-set、text-style（字号/字体/颜色/下划线/高亮/阴影/强调标记/语言方向…）、para（对齐/行距/缩进/分页控制）、columns、list、tabs、dropcap、shape（填充/描边/虚线/阴影/倒影/透明度/几何/图像填充）、image、image-mask、path、object（锁定/无障碍/题注/翻转）、align、zorder、table（表头表尾/冻结/行高列宽/隐藏行列）、table-style（文字样式/填充/对齐/换行/内边距）、table-sort、table-move、table-move-col、table-format（货币/数字/百分比）、chart（含 title/labels 开关）、chart-data、chart-style、chart-axis、slide（背景/渐变/图片/显隐/页码位置）、doc（尺寸 --scale/循环/自动播放/语言）、build/build-order、transition、link、comment-set/comment-add、media/media-set、set-image、group/ungroup、del/dup-shape、skip、del/dup-slide、add-slide、change-layout、insert-image(-paste)、new、batch、edit、export-pdf、export-png。',
  '取帮助用 `["help"]`。'
].join(' ')

export function apply(ctx, config = {}) {
  config = config || {}
  const projectRoot = config.projectRoot
    || process.env.KN_PROJECT_ROOT
    || path.join(os.homedir(), 'PARA', '8.Code', 'Keynote')
  const timeoutMs = Number.isFinite(Number(config.timeoutMs)) && Number(config.timeoutMs) > 0
    ? Number(config.timeoutMs)
    : 180_000
  const maxOutputChars = Number.isFinite(Number(config.maxOutputChars)) && Number(config.maxOutputChars) > 0
    ? Number(config.maxOutputChars)
    : 40_000

  const toolPath = path.join(projectRoot, 'bin', 'kn')

  function clip(text) {
    if (text.length <= maxOutputChars) return text
    return `${text.slice(0, maxOutputChars)}\n…（输出已截断，共 ${text.length} 字符）`
  }

  function compose(stdout, stderr) {
    const out = (stdout || '').trimEnd()
    const err = (stderr || '').trimEnd()
    if (!err) return out
    if (!out) return err
    return `${out}\n\n[stderr]\n${err}`
  }

  const tool = defineTool({
    name: 'keynote_kn',
    description: DESCRIPTION,
    parameters: {
      args: {
        type: 'array',
        items: { type: 'string' },
        required: true,
        description: '完整的 kn 参数数组，第一个元素是子命令，例如 ["verify","deck.key"]；取帮助用 ["help"]。',
      },
      cwd: {
        type: 'string',
        description: '命令的工作目录；默认项目根目录（相对路径的文件名按它解析）。',
      },
    },
    output: {
      schema: {
        type: 'object',
        additionalProperties: false,
        properties: {
          command: { type: 'string', required: true },
          exitCode: { type: 'integer', required: true },
          output: { type: 'string', required: true },
        },
      },
      render: (_args, value) => [
        { type: 'text', text: `$ kn ${value.command}\n${value.output}` },
      ],
    },
    timeoutMs,
    isConcurrencySafe: (args) => READ_ONLY.has(Array.isArray(args?.args) ? args.args[0] : ''),
    async execute(args) {
      const argv = Array.isArray(args?.args) ? args.args.map(String) : []
      if (argv.length === 0) {
        return { command: '', exitCode: 2, output: 'args 不能为空；取帮助用 ["--help"]。' }
      }
      const cwd = args?.cwd ? path.resolve(String(args.cwd)) : projectRoot
      const printable = argv.map((a) => (a.includes(' ') ? JSON.stringify(a) : a)).join(' ')
      try {
        const { stdout, stderr } = await execFileAsync(toolPath, argv, {
          cwd,
          timeout: timeoutMs,
          maxBuffer: 32 * 1024 * 1024,
        })
        return { command: printable, exitCode: 0, output: clip(compose(stdout, stderr)) || '(无输出)' }
      } catch (error) {
        const timedOut = error?.killed || error?.signal === 'SIGTERM' || error?.code === 'ETIMEDOUT'
        const code = timedOut ? 124 : (Number.isInteger(error?.code) ? error.code : 1)
        const body = compose(error?.stdout, error?.stderr)
          || (timedOut ? `命令超时（${timeoutMs} ms）` : String(error?.message ?? error))
        return { command: printable, exitCode: code, output: clip(body) }
      }
    },
  })

  ctx.effect(() => ctx.tools.register(tool), 'dsh-keynote: keynote_kn tool')
}

