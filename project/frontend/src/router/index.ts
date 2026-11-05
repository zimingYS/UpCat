import { createRouter, createWebHistory } from 'vue-router'
import { getToken } from '@/utils/storage.ts'
import useUserStore from '@/stores/modules/user.ts'
import { LOGIN_URL, HOME_URL, REGISTER_URL, ROUTER_WHITE_LIST } from '@/config/index.ts'
import { USER_ROLE_KEY } from '@/dict/user-role.ts'

const router = createRouter({
  history: createWebHistory(import.meta.env.BASE_URL),
  routes: [
    {
      path: '/',
      redirect: () => {
        const token = getToken()
        if (!token) return LOGIN_URL
        const userStore = useUserStore()
        return userStore.isAdmin ? '/admin/dashboard' : HOME_URL
      }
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
    // 学生端：统一使用 Layout 布局
    {
      path: '/',
      component: () => import('@/layouts/Layout.vue'),
      children: [
        {
          path: HOME_URL,
          name: 'home',
          component: () => import('@/views/home/index.vue'),
          meta: { title: 'menu.home.title' }
        },
        {
          path: '/schedule',
          name: 'schedule',
          component: () => import('@/views/schedule/index.vue'),
          meta: { title: 'menu.schedule.title' }
        },
        {
          path: '/hall',
          name: 'hall',
          component: () => import('@/views/hall/index.vue'),
          meta: { title: 'menu.hall.title' }
        },
        {
          path: '/apply/:id',
          name: 'apply',
          component: () => import('@/views/apply/index.vue'),
          meta: { title: 'menu.hall.title' }
        },
        {
          path: '/mine',
          name: 'mine',
          component: () => import('@/views/mine/index.vue'),
          meta: { title: 'menu.mine.title' }
        },
        {
          path: '/ai',
          name: 'ai',
          component: () => import('@/views/ai/index.vue'),
          meta: { title: 'menu.ai.title' }
        },
        {
          path: '/notice',
          name: 'notice',
          component: () => import('@/views/notice/index.vue'),
          meta: { title: 'menu.notice.title' }
        },
        {
          path: '/notification',
          name: 'notification',
          component: () => import('@/views/notification/index.vue'),
          meta: { title: 'menu.notification.title' }
        },
        {
          path: '/regulation',
          name: 'regulation',
          component: () => import('@/views/regulation/index.vue'),
          meta: { title: 'menu.regulation.title' }
        },
        {
          path: '/todo',
          name: 'todo',
          component: () => import('@/views/todo/index.vue'),
          meta: { title: 'menu.todo.title' }
        },
        {
          path: '/repair',
          name: 'repair',
          component: () => import('@/views/repair/index.vue'),
          meta: { title: 'menu.repair.title' }
        },
        {
          path: '/profile',
          name: 'profile',
          component: () => import('@/views/profile/index.vue'),
          meta: { title: 'menu.profile.title' }
        }
      ]
    },
    // 管理端：统一使用 AdminLayout 布局
    {
      path: '/admin',
      component: () => import('@/layouts/AdminLayout.vue'),
      redirect: '/admin/dashboard',
      children: [
        {
          path: 'dashboard',
          name: 'admin-dashboard',
          component: () => import('@/views/admin/DashboardPage.vue'),
          meta: { title: 'menu.admin.dashboard', requireAdmin: true }
        },
        {
          path: 'documents',
          name: 'admin-documents',
          component: () => import('@/views/admin/DocumentManagePage.vue'),
          meta: { title: 'menu.admin.documents', requireAdmin: true, roles: [USER_ROLE_KEY.KNOWLEDGE_ADMIN, USER_ROLE_KEY.SYSTEM_ADMIN] }
        },
        {
          path: 'knowledge',
          name: 'admin-knowledge',
          component: () => import('@/views/admin/KnowledgeBasePage.vue'),
          meta: { title: 'menu.admin.knowledge', requireAdmin: true, roles: [USER_ROLE_KEY.KNOWLEDGE_ADMIN, USER_ROLE_KEY.SYSTEM_ADMIN] }
        },
        {
          path: 'repairs',
          name: 'admin-repairs',
          component: () => import('@/views/admin/RepairManagePage.vue'),
          meta: { title: 'menu.admin.repairs', requireAdmin: true, roles: [USER_ROLE_KEY.SERVICE_ADMIN, USER_ROLE_KEY.SYSTEM_ADMIN] }
        },
        {
          path: 'courses',
          name: 'admin-courses',
          component: () => import('@/views/admin/CourseManagePage.vue'),
          meta: { title: 'menu.admin.courses', requireAdmin: true, roles: [USER_ROLE_KEY.SERVICE_ADMIN, USER_ROLE_KEY.SYSTEM_ADMIN] }
        },
        {
          path: 'announcements',
          name: 'admin-announcements',
          component: () => import('@/views/admin/AnnouncementManagePage.vue'),
          meta: { title: 'menu.admin.announcements', requireAdmin: true, roles: [USER_ROLE_KEY.SERVICE_ADMIN, USER_ROLE_KEY.SYSTEM_ADMIN] }
        },
        {
          path: 'agent',
          name: 'admin-agent',
          component: () => import('@/views/admin/AgentManagePage.vue'),
          meta: { title: 'menu.admin.agent', requireAdmin: true, roles: [USER_ROLE_KEY.KNOWLEDGE_ADMIN, USER_ROLE_KEY.SYSTEM_ADMIN] }
        },
        {
          path: 'evaluation',
          name: 'admin-evaluation',
          component: () => import('@/views/admin/EvaluationPage.vue'),
          meta: { title: 'menu.admin.evaluation', requireAdmin: true, roles: [USER_ROLE_KEY.KNOWLEDGE_ADMIN, USER_ROLE_KEY.SYSTEM_ADMIN] }
        },
        {
          path: 'users',
          name: 'admin-users',
          component: () => import('@/views/admin/UserManagePage.vue'),
          meta: { title: 'menu.admin.users', requireAdmin: true, roles: [USER_ROLE_KEY.SYSTEM_ADMIN] }
        },
        {
          path: 'dictionaries',
          name: 'admin-dictionaries',
          component: () => import('@/views/admin/DictionaryManagePage.vue'),
          meta: { title: 'menu.admin.dictionaries', requireAdmin: true, roles: [USER_ROLE_KEY.SYSTEM_ADMIN] }
        },
        {
          path: 'semesters',
          name: 'admin-semesters',
          component: () => import('@/views/admin/SemesterManagePage.vue'),
          meta: { title: 'menu.admin.semesters', requireAdmin: true, roles: [USER_ROLE_KEY.SERVICE_ADMIN, USER_ROLE_KEY.SYSTEM_ADMIN] }
        },
        {
          path: 'workflows',
          name: 'admin-workflows',
          component: () => import('@/views/admin/WorkflowManagePage.vue'),
          meta: { title: 'menu.admin.workflows', requireAdmin: true, roles: [USER_ROLE_KEY.KNOWLEDGE_ADMIN, USER_ROLE_KEY.SYSTEM_ADMIN] }
        }
      ]
    },
    {
      path: '/:pathMatch(.*)*',
      redirect: '/'
    }
  ],
})

/**
 * 全局前置守卫：仅做体验控制（跳转登录页等），不是安全边界。
 * 真正的权限校验由后端接口兜底，前端 requireAdmin 仅用于路由可见性控制。
 */
router.beforeEach((to, _from, next) => {
  const token = getToken()
  // 白名单页面（登录/注册）
  if (ROUTER_WHITE_LIST.includes(to.path)) {
    // 已登录访问登录页 → 按角色跳工作台
    if (token && to.path === LOGIN_URL) {
      const userStore = useUserStore()
      return next(userStore.isAdmin ? '/admin/dashboard' : HOME_URL)
    }
    return next()
  }
  // 需鉴权页面
  if (!token) {
    return next({ path: LOGIN_URL, query: { redirect: to.fullPath } })
  }
  // 管理端权限校验：requireAdmin 需要管理员角色
  if (to.meta?.requireAdmin) {
    const userStore = useUserStore()
    if (!userStore.isAdmin) {
      return next(HOME_URL)
    }
    // 细粒度角色校验：meta.roles 为空表示全部管理员可访问
    const allowedRoles = (to.meta.roles as string[]) || []
    if (allowedRoles.length > 0 && !allowedRoles.some(r => userStore.roles.includes(r))) {
      return next('/admin/dashboard')
    }
    return next()
  }
  next()
})

export default router
