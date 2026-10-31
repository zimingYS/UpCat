import { createRouter, createWebHistory } from 'vue-router'
import { getToken } from '@/utils/storage.ts'
import { LOGIN_URL, HOME_URL, REGISTER_URL, ROUTER_WHITE_LIST } from '@/config/index.ts'

const router = createRouter({
  history: createWebHistory(import.meta.env.BASE_URL),
  routes: [
    {
      path: '/',
      name: 'portal',
      component: () => import('@/views/portal/index.vue'),
      meta: { title: 'menu.portal.title' }
    },
    {
      path: LOGIN_URL,
      name: 'login',
      component: () => import('@/views/login/index.vue'),
      meta: { title: 'menu.login.auth' }
    },
    {
      path: REGISTER_URL,
      name: 'register',
      component: () => import('@/views/register/index.vue'),
      meta: { title: 'menu.register.auth' }
    },
    {
      path: HOME_URL,
      name: 'home',
      component: () => import('@/views/home/index.vue'),
      meta: { title: 'menu.home.auth' }
    },
    {
      path: '/:pathMatch(.*)*',
      redirect: '/'
    }
  ],
})

/** 全局前置守卫：登录态校验 */
router.beforeEach((to, _from, next) => {
  const token = getToken()
  // 白名单页面（主页/登录/注册）
  if (ROUTER_WHITE_LIST.includes(to.path)) {
    // 已登录访问登录页 → 跳工作台
    if (token && to.path === LOGIN_URL) {
      return next(HOME_URL)
    }
    return next()
  }
  // 需鉴权页面
  if (!token) {
    return next({ path: LOGIN_URL, query: { redirect: to.fullPath } })
  }
  next()
})

export default router
