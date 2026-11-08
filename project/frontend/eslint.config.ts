import { globalIgnores } from 'eslint/config'
import { defineConfigWithVueTs, vueTsConfigs } from '@vue/eslint-config-typescript'
import pluginVue from 'eslint-plugin-vue'
import pluginOxlint from 'eslint-plugin-oxlint'
import skipFormatting from 'eslint-config-prettier/flat'

// To allow more languages other than `ts` in `.vue` files, uncomment the following lines:
// import { configureVueProject } from '@vue/eslint-config-typescript'
// configureVueProject({ scriptLangs: ['ts', 'tsx'] })
// More info at https://github.com/vuejs/eslint-config-typescript/#advanced-setup

export default defineConfigWithVueTs(
  {
    name: 'app/files-to-lint',
    files: ['**/*.{vue,ts,mts,tsx}'],
  },

  globalIgnores(['**/dist/**', '**/dist-ssr/**', '**/coverage/**']),

  ...pluginVue.configs['flat/essential'],
  vueTsConfigs.recommended,

  {
    // 路由级组件遵循「组件名与所在目录同名」的约定（views/<模块>/index.vue、detail.vue、list.vue，
    // 以及 layouts/Layout.vue、登录 Loading、Header 下的 Dark/Language），重命名会牵动路由与
    // 大量 import。vue/multi-word-component-names 官方提供 ignores 选项用于该约定场景，
    // 此处仅豁免这些既有名称，规则本身保持开启。
    name: 'app/vue-component-name-convention',
    files: ['**/*.vue'],
    rules: {
      'vue/multi-word-component-names': [
        'error',
        { ignores: ['index', 'detail', 'list', 'Layout', 'Loading', 'Dark', 'Language'] }
      ]
    }
  },

  ...pluginOxlint.buildFromOxlintConfigFile('.oxlintrc.json'),

  skipFormatting,
)
