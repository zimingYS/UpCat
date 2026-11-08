import { fileURLToPath, URL } from 'node:url'
import { defineConfig, loadEnv } from 'vite'
import vue from '@vitejs/plugin-vue'
import vueDevTools from 'vite-plugin-vue-devtools'
import Unocss from 'unocss/vite'
import { createSvgIconsPlugin } from 'vite-plugin-svg-icons'
import { GLOBAL_STORE_KEY } from './src/config/index.ts'

// https://vite.dev/config/
export default defineConfig(({ mode }) => {
  const env = loadEnv(mode, process.cwd())
  return {
    plugins: [
      vue(),
      vueDevTools(),
      Unocss(),
      createSvgIconsPlugin({
        iconDirs: [fileURLToPath(new URL('./src/assets/icons', import.meta.url))],
        symbolId: 'icon-[dir]-[name]'
      }),
      // 首屏防闪烁脚本与 Pinia 持久化共用同一 storage key（单一来源：src/config/index.ts）。
      // 注意：transformIndexHtml 是插件钩子，必须放在 plugins 数组的插件对象内；
      // 写成 defineConfig 顶层属性会被 Vite 静默忽略（占位符原样进产物 →
      // 首屏脚本 ReferenceError → 首屏主题失效）。
      {
        name: 'inject-global-store-key',
        transformIndexHtml(html: string) {
          return html.replace("__APP_GLOBAL_STORE_KEY__", JSON.stringify(GLOBAL_STORE_KEY))
        }
      }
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
    server: {
      host: '0.0.0.0',
      port: 5173,
      open: true,
      proxy: {
        // 保留 /api/v1 前缀原样转发到后端（后端路由即 /api/v1/*）
        [env.VITE_WEB_BASE_API || '/api/v1']: {
          target: env.VITE_SERVER || 'http://localhost:8080',
          changeOrigin: true
        }
      }
    }
  }
})
