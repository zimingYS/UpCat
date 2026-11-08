import { createRouter, createWebHistory } from 'vue-router'
import { getToken } from '@/utils/storage.ts'
import useUserStore from '@/stores/modules/user.ts'
import { LOGIN_URL, HOME_URL, REGISTER_URL, ROUTER_WHITE_LIST } from '@/config/index.ts'


const blankPage = () => import('@/views/blank/index.vue')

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
          meta: { title: 'menu.portal.side.board' }
        },
        {
          path: '/schools',
          name: 'schools',
          component: () => import('@/views/schools/list.vue'),
          meta: { title: 'menu.portal.side.schools' }
        },
        {
          path: '/schools/:id',
          name: 'school-detail',
          component: () => import('@/views/schools/index.vue'),
          meta: { title: 'menu.portal.side.schools' }
        },
        {
          path: '/plan',
          name: 'plan',
          component: () => import('@/views/plan/index.vue'),
          meta: { title: 'menu.portal.side.plan' }
        },
        {
          path: '/applications',
          name: 'applications',
          component: () => import('@/views/applications/index.vue'),
          meta: { title: 'menu.portal.side.progress' }
        },
        {
          path: '/jobs',
          name: 'jobs',
          component: () => import('@/views/jobs/index.vue'),
          meta: { title: 'menu.portal.side.jobs' }
        },
        {
          path: '/resume',
          name: 'resume',
          component: () => import('@/views/resume/index.vue'),
          meta: { title: 'menu.portal.side.resume' }
        },
        {
          path: '/interview',
          name: 'interview',
          component: () => import('@/views/interview/index.vue'),
          meta: { title: 'menu.portal.side.interview' }
        },
        {
          path: '/ai',
          name: 'ai',
          component: () => import('@/views/ai/index.vue'),
          meta: { title: 'menu.portal.side.product' }
        },
        {
          path: '/assessment',
          name: 'assessment',
          component: () => import('@/views/assessment/index.vue'),
          meta: { title: 'menu.portal.side.test' }
        },
        {
          path: '/direction',
          name: 'direction',
          component: blankPage,
          meta: { title: 'menu.portal.side.direction' }
        },
        {
          path: '/news',
          name: 'news',
          component: () => import('@/views/news/index.vue'),
          meta: { title: 'menu.portal.side.newsCenter' }
        },
        {
          path: '/consult',
          name: 'consult',
          component: () => import('@/views/consult/index.vue'),
          meta: { title: 'menu.portal.side.consult' }
        },
        {
          path: '/profile',
          name: 'profile',
          component: () => import('@/views/profile/index.vue'),
          meta: { title: 'menu.portal.side.profile' }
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
          meta: { title: 'menu.admin.side.dashboard', requireAdmin: true }
        },
        {
          path: 'users',
          name: 'admin-users',
          component: blankPage,
          meta: { title: 'menu.admin.side.users', requireAdmin: true }
        },
        {
          path: 'students',
          name: 'admin-students',
          component: blankPage,
          meta: { title: 'menu.admin.side.students', requireAdmin: true }
        },
        {
          path: 'jobs',
          name: 'admin-jobs',
          component: blankPage,
          meta: { title: 'menu.admin.side.jobs', requireAdmin: true }
        },
        {
          path: 'resumes',
          name: 'admin-resumes',
          component: blankPage,
          meta: { title: 'menu.admin.side.resumes', requireAdmin: true }
        },
        {
          path: 'reports',
          name: 'admin-reports',
          component: blankPage,
          meta: { title: 'menu.admin.side.reports', requireAdmin: true }
        },
        {
          path: 'schools',
          name: 'admin-schools',
          component: () => import('@/views/admin/SchoolsPage.vue'),
          meta: { title: 'menu.admin.side.schools', requireAdmin: true }
        },
        {
          path: 'tags',
          name: 'admin-tags',
          component: () => import('@/views/admin/TagsPage.vue'),
          meta: { title: 'menu.admin.side.tags', requireAdmin: true }
        },
        {
          path: 'knowledge',
          name: 'admin-knowledge',
          component: () => import('@/views/admin/KnowledgePage.vue'),
          meta: { title: 'menu.admin.side.knowledge', requireAdmin: true }
        },
        {
          path: 'articles',
          name: 'admin-articles',
          component: () => import('@/views/admin/ArticlesPage.vue'),
          meta: { title: 'menu.admin.side.articles', requireAdmin: true }
        },
        {
          path: 'monitor',
          name: 'admin-monitor',
          component: () => import('@/views/admin/MonitorPage.vue'),
          meta: { title: 'menu.admin.side.monitor', requireAdmin: true }
        },
        {
          path: 'settings',
          name: 'admin-settings',
          component: () => import('@/views/admin/SettingsPage.vue'),
          meta: { title: 'menu.admin.side.settings', requireAdmin: true }
        }
      ]
    },
    // 教师端：统一使用 TeacherLayout 布局
    {
      path: '/teacher',
      component: () => import('@/layouts/TeacherLayout.vue'),
      redirect: '/teacher/board',
      children: [
        {
          path: 'board',
          name: 'teacher-board',
          component: () => import('@/views/teacher/board/index.vue'),
          meta: { title: 'menu.teacher.side.board', requireAdmin: true }
        },
        {
          path: 'students',
          name: 'teacher-students',
          component: () => import('@/views/teacher/students/index.vue'),
          meta: { title: 'menu.teacher.side.students', requireAdmin: true }
        },
        {
          path: 'jobs',
          name: 'teacher-jobs',
          component: () => import('@/views/teacher/jobs/index.vue'),
          meta: { title: 'menu.teacher.side.jobs', requireAdmin: true }
        },
        {
          path: 'schools',
          name: 'teacher-schools',
          // 复用学生端院校库页面：教师只读浏览（收藏按钮仅对学生显示）
          component: () => import('@/views/schools/list.vue'),
          meta: { title: 'menu.teacher.side.schools', requireAdmin: true }
        },
        {
          path: 'resumes',
          name: 'teacher-resumes',
          component: () => import('@/views/teacher/resumes/index.vue'),
          meta: { title: 'menu.teacher.side.resumes', requireAdmin: true }
        },
        {
          path: 'articles',
          name: 'teacher-articles',
          component: () => import('@/views/teacher/articles/index.vue'),
          meta: { title: 'menu.teacher.side.articles', requireAdmin: true }
        },
        {
          path: 'chat',
          name: 'teacher-chat',
          component: () => import('@/views/teacher/chat/index.vue'),
          meta: { title: 'menu.teacher.side.chat', requireAdmin: true }
        },
        {
          path: 'destination',
          name: 'teacher-destination',
          component: () => import('@/views/teacher/destination/index.vue'),
          meta: { title: 'menu.teacher.side.destination', requireAdmin: true }
        },
        {
          path: 'profile',
          name: 'teacher-profile',
          component: () => import('@/views/teacher/profile/index.vue'),
          meta: { title: 'menu.teacher.side.profile', requireAdmin: true }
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
  // 管理端/教师端权限校验：requireAdmin 标记需特权角色
  if (to.meta?.requireAdmin) {
    const userStore = useUserStore()
    // /teacher/* 路由：teacher 或 admin 可访问；/admin/* 路由：仅 admin
    if (to.path.startsWith('/teacher')) {
      if (!userStore.roles.includes('teacher') && !userStore.isAdmin) {
        return next(HOME_URL)
      }
    } else if (!userStore.isAdmin) {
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
