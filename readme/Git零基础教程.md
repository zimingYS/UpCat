# Git 零基础教程

> 适用环境：Windows 11 + Git 2.56（安装于 `D:\SoftWare\Coding\Git`）
> 使用方式：打开 **Git Bash**（开始菜单搜 Git Bash，或双击安装目录里的 `git-bash.exe`），跟着敲即可。
> 约定：以 `$` 开头的行是你要输入的命令，`#` 后面是注释，不用输入。

---

## 一、Git 是什么

Git 是**版本管理工具**，作用一句话：**给项目拍快照，随时可以回到任何一次快照，还能多人协作互不覆盖。**

它管理的是整个文件夹（叫**仓库 repository / repo**）。不是单个文件，是一个项目目录。

三个高频概念，先记住名字：

| 概念 | 通俗解释 |
|------|----------|
| 工作区 | 你正在编辑的文件夹本身 |
| 暂存区 | "下一步要拍进快照的清单" |
| 本地仓库 | 已经拍下的所有快照（历史记录） |
| 远程仓库 | 放在云端（GitHub/Gitee/公司服务器）的那份 |

日常流程就是：**改文件 → 加入暂存区 → 提交成快照 → 推到云端**。

---

## 二、第一次使用前的配置

只需要做一次（配置存在 `C:\Users\97550\.gitconfig`，以后每次提交都会署上你的名字）。

```bash
# 你的名字和邮箱（会显示在提交记录里，建议和 GitHub/Gitee 账号一致）
git config --global user.name "你的名字"
git config --global user.email "你的邮箱@example.com"

# 让 git 输出带颜色，更好读
git config --global color.ui auto

# 中文文件名不显示成转义码
git config --global core.quotepath false

# 查看自己配了什么
git config --global --list
```

---

## 三、新建一个仓库（两种开局方式）

### 方式 A：本地文件夹从零开始

```bash
cd /d/SoftWare/Coding        # 进入你要放项目的目录（Git Bash 里 D 盘写作 /d/）
mkdir my-project             # 建文件夹
cd my-project
git init                     # 关键一步：把当前文件夹变成 Git 仓库
```

执行后目录里会多一个隐藏的 `.git` 文件夹——**这就是仓库本体，删了它版本历史就全没了，别动它。**

### 方式 B：把云端项目拉下来（更常见）

```bash
git clone https://github.com/用户名/仓库名.git
cd 仓库名
```

---

## 四、日常核心：四条命令打天下

90% 的日常就是下面这四步循环：

```bash
git status        # 1. 看看现在什么状态（哪些文件改了、哪些没进暂存区）
git add 文件名     # 2. 把改动放进暂存区（快照清单）
git add .         #    把当前目录所有改动都放进暂存区（最常用）
git commit -m "描述这次改了什么"   # 3. 拍快照（提交），描述必须写！
git push          # 4. 推到云端（如果配置了远程仓库）
```

**一个完整的例子：**

```bash
$ echo "hello" > README.md      # 随便建个文件
$ git status
# 会显示红色的 README.md —— 未跟踪（Git 还不管它）

$ git add README.md
$ git status
# 变成绿色 —— 已进暂存区，会被拍进下一次快照

$ git commit -m "第一次提交：添加 README"
$ git log --oneline              # 查看历史，每行一条快照
```

> **好习惯**：`commit` 描述写清楚"为什么改"或"改了什么"，例如 `修复登录页空指针` 而不是 `update`。一个月后的你会感谢现在的你。

---

## 五、查看历史与差异

```bash
git log                       # 完整历史（按 q 退出）
git log --oneline             # 每条快照一行，简洁
git log --oneline --graph     # 带分支图
git diff                      # 工作区里还没 add 的改动（逐行对比）
git diff --staged             # 已 add 但还没 commit 的改动
git show                      # 看最近一次提交的具体内容
```

---

## 六、撤销与反悔（急救包）

| 场景 | 命令 |
|------|------|
| 文件改乱了，想恢复到上次提交的样子 | `git restore 文件名` ⚠️ 未提交的修改会丢 |
| add 错了文件，撤出暂存区 | `git restore --staged 文件名`（文件内容不动） |
| commit 描述写错了，想改最后一条提交 | `git commit --amend -m "新描述"` |
| 想回到某次快照**看看**（不改动） | `git checkout 提交ID --oneline里的那串码` |
| 彻底回退到上一次提交（丢弃最新一次） | `git reset --hard HEAD~1` ⚠️⚠️ 高危，改动全丢，慎用 |

> 记忆法：**restore 撤"暂存"，reset 动"历史"**。动历史之前，先 `git log --oneline` 抄下当前提交码，反悔了还能回来。

---

## 七、分支（Branch）：平行世界

分支的意义：**在不动主线代码的情况下开发新功能，做完了再合并回来。**

```bash
git branch                     # 看所有分支（* 是当前所在）
git switch -c feature-login    # 创建并切换到新分支 feature-login
# ...正常 add / commit 干活...

git switch main                # 切回主分支
git merge feature-login        # 把新分支的成果合并进主线
git branch -d feature-login    # 合并完删掉分支
```

日常建议：**main 分支永远保持能用；任何新功能、实验都开新分支做。**

---

## 八、连接远程仓库（GitHub / Gitee / 公司 GitLab）

### 1. 在网页上建一个空仓库（不要勾选自动生成 README）

### 2. 关联并首次推送

```bash
git remote add origin https://github.com/用户名/仓库名.git
git push -u origin main        # -u 只需要第一次，以后直接 git push
```

### 3. 日常同步

```bash
git push                       # 本地快照推上云
git pull                       # 把云端的新内容拉下来合并（每天开工先 pull 一次）
```

推 HTTPS 地址时第一次会弹窗要求登录，用的是 Git 自带的凭据管理器，授权一次以后就不用管了。

### 4.（推荐进阶）配置 SSH 免密

```bash
ssh-keygen -t ed25519 -C "你的邮箱"   # 一路回车
cat ~/.ssh/id_ed25519.pub             # 复制输出的整行公钥
```

然后到 GitHub → Settings → SSH and GPG keys → New SSH key，粘贴保存。
之后远程地址用 SSH 格式：`git@github.com:用户名/仓库名.git`，推送再不用输密码。

---

## 九、.gitignore：哪些文件不该进仓库

在仓库根目录建一个 `.gitignore` 文件，写上不想被管理的文件模式：

```gitignore
# 编译产物
build/
dist/

# 依赖
node_modules/

# IDE 配置
.idea/
.vscode/

# 系统垃圾
Thumbs.db
.DS_Store

# 密钥、配置（千万别传上云！）
*.env
secret.*
```

> ⚠️ 已经被 Git 跟踪的文件，写进 .gitignore 也没用，需要先 `git rm --cached 文件名`。

---

## 十、常见报错对照表

| 报错/现象 | 原因 | 解决 |
|-----------|------|------|
| `fatal: not a git repository` | 当前目录不是仓库 | `cd` 到项目目录，或先 `git init` |
| 推送被拒 `rejected (fetch first)` | 云端有你没有的新提交 | 先 `git pull` 再 `git push` |
| 中文文件名显示 `\346\226\207...` | quotepath 默认开启 | `git config --global core.quotepath false` |
| `Please tell me who you are` | 没配姓名邮箱 | 见第二节配置 |
| 合并冲突 `CONFLICT` | 两人改了同一处 | 打开冲突文件，找 `<<<<<<<` 标记手动改完，`git add` 后 `git commit` |

---

## 十一、每日工作流速查卡

```bash
# ===== 上班开工 =====
git pull                        # 拉最新代码
git switch -c new-feature       # 开新分支干活

# ===== 干活中（循环）=====
git status && git diff          # 看改了啥
git add . && git commit -m "完成XX功能"
git push -u origin new-feature  # 推上去备份/发起合并请求(PR/MR)

# ===== 下班前 =====
git push                        # 确保当天成果已推云端
```

**背不下来没关系，收藏这份文档，遇到就查。**

---

## 附：学习路径建议

1. **第 1 周**：熟练第四节四条命令 + `git log`（单人项目够用）
2. **第 2 周**：学会分支（第七节）+ 撤销急救包（第六节）
3. **第 3 周**：连远程仓库，习惯 `pull → 改 → commit → push` 的循环
4. **之后**：了解 `git stash`（临时存改动）、`git rebase`、`git cherry-pick`，按需再学

> 最好的学法：拿一个真实小项目（哪怕是记笔记的文件夹）练手，`git init` 开始记录它的一生。
