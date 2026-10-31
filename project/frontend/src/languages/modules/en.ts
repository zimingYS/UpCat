export default {
  project: {
    title: "CampusGuide"
  },
  menu: {
    login: {
      auth: "Login",
      title: "CampusGuide",
      welcome: "Welcome to login",
      platform: "Campus Regulations & Service Assistant",
      description: "Campus Regulations & Service Assistant",
      account: "Account password login",
      in: "Log in",
      loading: "Be logging in",
      beiAnHao: "Website record number",
      picture: "I can't see it. Change it",
      toRegister: "No account? Sign up now",
      form: {
        loginName: "Please enter your username",
        password: "Please enter password",
        securityCode: "Please enter the verification code"
      },
      rules: {
        loginName: {
          required: "The user name cannot be empty",
          validator: "The account can only contain numbers and letters"
        },
        password: {
          required: "The password cannot be empty",
          validator1: "6 to 20 characters in length",
          validator2: "The password must contain both numbers and letters"
        },
        securityCode: {
          required: "The verification code cannot be empty"
        }
      }
    },
    register: {
      auth: "Register",
      title: "CampusGuide",
      welcome: "Welcome to register",
      description: "Join CampusGuide and start your smart service journey",
      account: "Account password register",
      in: "Register",
      loading: "Be registering",
      toLogin: "Already have an account? Login",
      form: {
        loginName: "Please enter your username",
        password: "Please enter password",
        confirmPassword: "Please confirm password",
        securityCode: "Please enter the verification code"
      },
      rules: {
        loginName: {
          required: "The user name cannot be empty",
          validator: "The account can only contain numbers and letters"
        },
        password: {
          required: "The password cannot be empty",
          validator1: "6 to 20 characters in length",
          validator2: "The password must contain both numbers and letters"
        },
        confirmPassword: {
          required: "Please enter the password again",
          validator: "The two passwords do not match"
        },
        securityCode: {
          required: "The verification code cannot be empty"
        }
      }
    },
    home: {
      auth: "Console",
      welcome: "Welcome to CampusGuide"
    },
    portal: {
      title: "CampusGuide",
      subtitle: "Campus Regulations & Service Assistant",
      slogan: "Regulations · Service Guidance · Smart Q&A",
      description: "Provides students with trusted queries and process guidance for regulations, scholarships, status, exams, leaves, dormitories, etc.",
      painTitle: "Pain Points",
      pain: "Campus regulations are scattered, making it hard for students to quickly locate conditions, material lists and procedures.",
      funcTitle: "Core Features",
      func: {
        item1: "Upload PDF/Word regulation files and maintain versions",
        item2: "Answer questions based on retrieval results with source citations",
        item3: "Generate handling steps, material lists and precautions",
        item4: "Manage knowledge docs, query history and hot question stats"
      },
      highlightTitle: "Demo Highlight",
      highlight: "Upload a new regulation, ask \"what materials are needed for X\", the system gives steps and locates the source.",
      scopeTitle: "First-version Scope",
      scope: "Focus on one or two high-frequency affairs; no dependency on internal school system APIs.",
      challengeTitle: "Main Challenges",
      challenge: "Document parsing, retrieval recall quality, policy versioning and answer citation accuracy.",
      tags: {
        recommend: "Recommended",
        difficulty: "Difficulty Low—Mid",
        domain: "Campus & Education"
      },
      footerTags: {
        t1: "Knowledge Q&A",
        t2: "Service Process",
        t3: "Campus Service"
      },
      ctaLogin: "Login",
      ctaRegister: "Sign up",
      ctaTry: "Try now",
      navHome: "Home",
      navLogin: "Login",
      navRegister: "Register",
      navConsole: "Console",
      navLogout: "Logout"
    }
  },
  button: {
    logout: "Logout",
    confirm: "Confirm",
    cancel: "Cancel"
  },
  header: {
    lightMode: "Light mode",
    darkMode: "Dark mode",
    language: "Language translation",
    languageList: {
      chinese: "Chinese",
      english: "English"
    }
  },
  msg: {
    success: "Operation successful",
    fail: "Operation failed. Please refresh and try again",
    validFail: "Validation failed. Please check the form contents",
    remind: "Friendly reminder:",
    logIn: "Please log in again",
    yzmFail: "Captcha acquisition failed",
    registerSuccess: "Registration successful, please log in",
    loginSuccess: "Login successful"
  }
};