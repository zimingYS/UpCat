import { createRouter, createWebHistory } from 'vue-router'
import type { RouteLocationNormalized } from 'vue-router'
import { getToken } from '@/utils/storage.ts'
import useUserStore from '@/stores/modules/user.ts'
import { LOGIN_URL, HOME_URL, REGISTER_URL, ROUTER_WHITE_LIST } from '@/config/index.ts'


const blankPage = () => import('@/views/blank/index.vue')

/**
 * 各角色默认落地页：教师 / 管理员各自回本端，避免被送回学生端页面。
 * （必须在 pinia 已安装后调用，因此写成函数而非常量。）
 */
const roleHome = () => {
  const userStore = useUserStore()
  if (userStore.isAdmin) return '/admin/dashboard'
  if ((userStore.roles || []).includes('teacher')) return '/teacher/board'
  return HOME_URL
}

/**
 * 端归属：三个布局各自成端，账号只能在所属端内活动。
 * 任何跨端跳转（含手改地址栏、旧书签、历史记录）都会被守卫送回本端首页。
 */
type Portal = 'student' | 'admin' | 'teacher'

const portalOf = (to: RouteLocationNormalized): Portal | undefined =>
  to.matched.map((record) => record.meta?.portal as Portal | undefined).find(Boolean)

/** 当前账号能否进入该端：管理端仅 admin，教师端 teacher + admin，学生端仅 student */
const canEnterPortal = (portal: Portal) => {
  const userStore = useUserStore()
  const roles = userStore.roles || []
  if (portal === 'admin') return userStore.isAdmin
  if (portal === 'teacher') return roles.includes('teacher') || userStore.isAdmin
  return roles.includes('student')
}

const router = createRouter({
  history: createWebHistory(import.meta.env.BASE_URL),
  routes: [
    {
      path: '/',
      redirect: () => {
        const token = getToken()
        if (!token) return LOGIN_URL
        return roleHome()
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
      meta: { portal: 'student' },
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
          path: '/jobs/:id',
          name: 'jobDetail',
          component: () => import('@/views/jobs/detail.vue'),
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
      meta: { portal: 'admin' },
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
          component: () => import('@/views/admin/JobsPage.vue'),
          meta: { title: 'menu.admin.side.jobs', requireAdmin: true }
        },
        {
          // 端内职位详情：复用学生端详情视图，但保留管理端布局与返回路径
          path: 'jobs/:id',
          name: 'admin-job-detail',
          component: () => import('@/views/jobs/detail.vue'),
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
      meta: { portal: 'teacher' },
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
          // requireAdmin 语义为「端内特权页」：guard 对 /teacher 前缀放行教师与管理员
          meta: { title: 'menu.teacher.side.jobs', requireAdmin: true }
        },
        {
          // 端内职位详情：复用学生端详情视图，不跳出教师端布局
          path: 'jobs/:id',
          name: 'teacher-job-detail',
          component: () => import('@/views/jobs/detail.vue'),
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
          // 端内院校详情：返回键回 /teacher/schools，不会再落到学生端
          path: 'schools/:id',
          name: 'teacher-school-detail',
          component: () => import('@/views/schools/index.vue'),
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
      return next(roleHome())
    }
    return next()
  }
  // 需鉴权页面
  if (!token) {
    // replace：被拦截的页面不留在历史里，登录后按返回键不会回到登录前的学生端页面
    return next({ path: LOGIN_URL, query: { redirect: to.fullPath }, replace: true })
  }
  // 端归属校验：先于页面权限，保证不会出现「教师打开学生端页面后无路可退」
  const portal = portalOf(to)
  if (portal && !canEnterPortal(portal)) {
    return next(roleHome())
  }
  // 管理端/教师端权限校验：requireAdmin 标记需特权角色
  if (to.meta?.requireAdmin) {
    const userStore = useUserStore()
    // /teacher/* 路由：teacher 或 admin 可访问；/admin/* 路由：仅 admin
    if (to.path.startsWith('/teacher')) {
      if (!userStore.roles.includes('teacher') && !userStore.isAdmin) {
        return next(roleHome())
      }
    } else if (!userStore.isAdmin) {
      // 教师误入 /admin/* → 回教师端首页（而不是学生端）
      return next(roleHome())
    }
    // 细粒度角色校验：meta.roles 为空表示全部管理员可访问
    const allowedRoles = (to.meta.roles as string[]) || []
    if (allowedRoles.length > 0 && !allowedRoles.some(r => userStore.roles.includes(r))) {
      return next(roleHome())
    }
    return next()
  }
  next()
})

export default router
