import { existsSync, readFileSync, readdirSync } from 'node:fs'
import { join, relative, sep } from 'node:path'
import { fileURLToPath, URL } from 'node:url'
import { defineConfig, loadEnv } from 'vite'
import type { Plugin } from 'vite'
import vue from '@vitejs/plugin-vue'
import vueDevTools from 'vite-plugin-vue-devtools'
import Unocss from 'unocss/vite'

/**
 * 轻量 SVG sprite 插件（替代 vite-plugin-svg-icons → svg-baker 老依赖链）。
 *
 * 保留原有约定：虚拟模块 `virtual:svg-icons-register` 在浏览器端注入一份隐藏
 * sprite，`symbolId` 规则为 `icon-[dir]-[name]`，与 GlobalIcon / SvgIcon 对齐。
 * 去掉 svg-baker 后不再引入 postcss@5 / micromatch@3 / braces@2 /
 * source-map-resolve 等已停止维护且带已知漏洞的传递依赖。
 */
const SVG_VIRTUAL_ID = 'virtual:svg-icons-register'
const SVG_RESOLVED_ID = '\0svg-icons-register'
const SVG_DOM_ID = '__upcat_svg_sprite__'

function collectSvgFiles(dir: string): string[] {
  if (!existsSync(dir)) return []
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const full = join(dir, entry.name)
    if (entry.isDirectory()) return collectSvgFiles(full)
    return entry.isFile() && entry.name.toLowerCase().endsWith('.svg') ? [full] : []
  })
}

function symbolIdOf(file: string, root: string): string {
  const rel = relative(root, file).split(sep).join('/').replace(/\.svg$/i, '')
  return `icon-${rel.split('/').join('-')}`
}

function svgToSymbol(content: string, id: string): { symbol: string; defs: string } {
  const inner = content
    .replace(/^[\s\S]*?<svg\b[^>]*>/i, '')
    .replace(/<\/svg>\s*$/i, '')
  const viewBox = content.match(/<svg\b[^>]*\bviewBox\s*=\s*["']([^"']+)["']/i)?.[1] ?? '0 0 24 24'
  // clipPath / mask 等定义提到 sprite 顶层，避免 <use> 的 shadow tree 内引用失效。
  const defs = inner.match(/<defs\b[\s\S]*?<\/defs>/gi)?.join('') ?? ''
  const body = inner.replace(/<defs\b[\s\S]*?<\/defs>/gi, '')
  return { symbol: `<symbol id="${id}" viewBox="${viewBox}">${body}</symbol>`, defs }
}

function createSvgSpritePlugin(iconDir: string): Plugin {
  return {
    name: 'upcat:svg-sprite',
    enforce: 'pre',
    resolveId(id) {
      return id === SVG_VIRTUAL_ID ? SVG_RESOLVED_ID : undefined
    },
    load(id) {
      if (id !== SVG_RESOLVED_ID) return undefined
      const parsed = collectSvgFiles(iconDir)
        .sort()
        .map((file) => svgToSymbol(readFileSync(file, 'utf8'), symbolIdOf(file, iconDir)))
      const sprite =
        `<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" ` +
        `style="position:absolute;width:0;height:0;overflow:hidden" aria-hidden="true">` +
        `${parsed.map((item) => item.defs).join('')}${parsed.map((item) => item.symbol).join('')}</svg>`
      return `
const sprite = ${JSON.stringify(sprite)};
if (typeof document !== 'undefined' && !document.getElementById('${SVG_DOM_ID}')) {
  var holder = document.createElement('div');
  holder.innerHTML = sprite;
  var node = holder.firstElementChild;
  if (node) {
    node.id = '${SVG_DOM_ID}';
    document.body.insertBefore(node, document.body.firstChild);
  }
}
export default {};
`
    },
    configureServer(server) {
      const onIconChange = (file: string) => {
        if (file.startsWith(iconDir) && file.toLowerCase().endsWith('.svg')) {
          server.ws.send({ type: 'full-reload' })
        }
      }
      server.watcher.add(iconDir)
      server.watcher.on('add', onIconChange)
      server.watcher.on('unlink', onIconChange)
      server.watcher.on('change', onIconChange)
    }
  }
}

// https://vite.dev/config/
export default defineConfig(({ mode }) => {
  const env = loadEnv(mode, process.cwd())
  return {
    plugins: [
      vue(),
      vueDevTools(),
      Unocss(),
      createSvgSpritePlugin(fileURLToPath(new URL('./src/assets/icons', import.meta.url)))
    ],
    resolve: {
      alias: {
        '@': fileURLToPath(new URL('./src', import.meta.url)),
      },
    },
    css: {
      preprocessorOptions: {
        scss: {
          additionalData: '@use "@/styles/variable.scss" as *;'
        }
      }
    },
    build: {
      // Vite 8（rolldown/oxc）压缩 CSS 会把标准 backdrop-filter 剥成只剩 -webkit- 前缀，
      // 导致玻璃模糊在 Chromium 上失效（computed 值变 none）；关闭 CSS 压缩保留双写
      cssMinify: false
    },
    server: {
      host: '0.0.0.0',
      port: 5173,
      open: true,
      proxy: {
        // 保留 /api/v1 前缀原样转发到后端（后端路由即 /api/v1/*）
        [env.VITE_WEB_BASE_API || '/api/v1']: {
          target: env.VITE_SERVER || 'http://localhost:8080',
          changeOrigin: true,
          // WebSocket 通知通道（/ws/notifications）需要代理升级头
          ws: true
        }
      }
    }
  }
})
