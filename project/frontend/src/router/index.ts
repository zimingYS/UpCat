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
    // 学生端：统一使用 KoiLayout 布局
    {
      path: '/',
      component: () => import('@/layouts/KoiLayout.vue'),
      children: [
        {
          path: HOME_URL,
          name: 'home',
          component: () => import('@/views/home/index.vue'),
          meta: { title: 'menu.home.title' }
        },
        {
          path: '/hall',
          name: 'hall',
          component: () => import('@/views/home/index.vue'),
          meta: { title: 'menu.hall.title' }
        },
        {
          path: '/apply/:id',
          name: 'apply',
          component: () => import('@/views/home/index.vue'),
          meta: { title: 'menu.hall.title' }
        },
        {
          path: '/mine',
          name: 'mine',
          component: () => import('@/views/home/index.vue'),
          meta: { title: 'menu.mine.title' }
        },
        {
          path: '/ai',
          name: 'ai',
          component: () => import('@/views/home/index.vue'),
          meta: { title: 'menu.ai.title' }
        },
        {
          path: '/notice',
          name: 'notice',
          component: () => import('@/views/home/index.vue'),
          meta: { title: 'menu.notice.title' }
        },
        {
          path: '/regulation',
          name: 'regulation',
          component: () => import('@/views/home/index.vue'),
          meta: { title: 'menu.regulation.title' }
        },
        {
          path: '/todo',
          name: 'todo',
          component: () => import('@/views/home/index.vue'),
          meta: { title: 'menu.todo.title' }
        },
        {
          path: '/profile',
          name: 'profile',
          component: () => import('@/views/home/index.vue'),
          meta: { title: 'menu.profile.title' }
        }
      ]
    },
    // 管理端：统一使用 KoiAdminLayout 布局
    {
      path: '/admin',
      component: () => import('@/layouts/KoiAdminLayout.vue'),
      redirect: '/admin/dashboard',
      children: [
        {
          path: 'dashboard',
          name: 'admin-dashboard',
          component: () => import('@/views/home/index.vue'),
          meta: { title: 'menu.admin.dashboard', requireAdmin: true }
        },
        {
          path: 'documents',
          name: 'admin-documents',
          component: () => import('@/views/home/index.vue'),
          meta: { title: 'menu.admin.documents', requireAdmin: true }
        },
        {
          path: 'knowledge',
          name: 'admin-knowledge',
          component: () => import('@/views/home/index.vue'),
          meta: { title: 'menu.admin.knowledge', requireAdmin: true }
        },
        {
          path: 'repairs',
          name: 'admin-repairs',
          component: () => import('@/views/home/index.vue'),
          meta: { title: 'menu.admin.repairs', requireAdmin: true }
        },
        {
          path: 'courses',
          name: 'admin-courses',
          component: () => import('@/views/home/index.vue'),
          meta: { title: 'menu.admin.courses', requireAdmin: true }
        },
        {
          path: 'announcements',
          name: 'admin-announcements',
          component: () => import('@/views/home/index.vue'),
          meta: { title: 'menu.admin.announcements', requireAdmin: true }
        },
        {
          path: 'agent',
          name: 'admin-agent',
          component: () => import('@/views/home/index.vue'),
          meta: { title: 'menu.admin.agent', requireAdmin: true }
        },
        {
          path: 'evaluation',
          name: 'admin-evaluation',
          component: () => import('@/views/home/index.vue'),
          meta: { title: 'menu.admin.evaluation', requireAdmin: true }
        }
      ]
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
  // 管理端权限校验：requireAdmin 需要管理员角色
  if (to.meta?.requireAdmin) {
    // TODO: 接入角色判断，当前先放行，由后端接口兜底
    return next()
  }
  next()
})

export default router
