![ToolBox_logo](https://github.com/user-attachments/assets/98db71e1-14e3-420c-9617-896179bed8d7)

---

[![GitHub release (latest by date including pre-releases)](https://img.shields.io/github/v/release/ZiHaoSaMa66/OsEasy-ToolBox?label=%E6%9C%80%E6%96%B0%E7%89%88&style=for-the-badge&include_prereleases&color=pink)](https://github.com/ZiHaoSaMa66/OsEasy-ToolBox/releases)
[![GitHub release](https://img.shields.io/github/release/ZiHaoSaMa66/OsEasy-ToolBox.svg?color=green&style=for-the-badge&label=%E7%A8%B3%E5%AE%9A%E7%89%88)](https://github.com/ZiHaoSaMa66/OsEasy-ToolBox/releases/latest)
![GitHub all releases download](https://img.shields.io/github/downloads/ZiHaoSaMa66/OsEasy-ToolBox/total?style=for-the-badge&label=%E6%80%BB%E4%B8%8B%E8%BD%BD%E9%87%8F&color=orange)
![GitHub Repo stars](https://img.shields.io/github/stars/ZiHaoSaMa66/OsEasy-ToolBox?style=for-the-badge&label=&color=yellow)

> [!IMPORTANT]
> **工具箱需要以管理员权限运行！**  
> 适用于 `V10.8.2.4411` 桌面云环境的噢易学生端。  
> 如果系统为 **Windows 7**，请使用[轻量版工具箱（已暂时停更）](https://github.com/ZiHaoSaMa66/OsEasy-ToolBox-Lite)。

## 为什么重写成 Rust

这不是为了追赶潮流，也不是为了故意抬高开发门槛。

原来的 Python 版本能用，但工具要长期活下去，光"能用"不够。它要能被安全地修改、被别人接手、被自动合并的改动反复打磨，而不能因为一次手滑或一段拼错的字符串就悄悄破坏系统。Rust 的选择只为一件事：**让这个工具可以被安全地维护**。

具体说就是：内存与类型安全由编译器兜底；所有不可避免的 Win32 / DLL 调用都被收进 `toolbox-sys` 这一个可审计的 crate，其余代码禁止 `unsafe`；字符串拼命令改成结构化调用；连"`unsafe` 有没有跑到边界之外"都有脚本检查。这样无论是人还是 AI 提交改动，都能更快地看出它会不会伤到使用者。

## 维护方式：AutoPR

我打算开启 AutoPR，让这个工具不再依赖某一个人有空才更新 —— 学生端版本变了、功能坏了、有人想加个小改进，都可以通过 PR 持续进来。

这意味着仓库会对低信任度的改动开放：依赖尽量少、危险操作尽量收窄、检查尽量自动化。这也是上面那些"看起来有点麻烦"的约束存在的原因：**不是不信任贡献者，而是让任何贡献者都能放心地被合并。**

## 未来是 AI 的时代

不必被"Rust 学习曲线陡"吓退。写代码的是人也是 AI，编译器会拦错，类型会说话，已有的测试会替你兜底。你不需要先成为 Rust 专家才能修一个按钮、补一个版本适配。

**尽管去造吧。**

## 免责声明

本项目仅供**教育研究**和**技术学习**目的，旨在学习研究软件运行机制和原理而生，禁止用于任何非法用途。  
本软件包含可能影响系统稳定的实验性代码，操作不当可能导致：系统数据丢失或损坏、应用程序异常崩溃等，使用者需自行承担所有操作风险，使用前应做好完整系统备份。

开发者/贡献者不对以下情况负责：

- 因使用本项目造成的直接/间接损失
- 违反用户所在机构相关规定导致的后果
- 因软件使用导致的任何法律纠纷

**继续使用即表示您已充分阅读、理解并同意承担所有相关风险及法律责任。**

## 🚀 快速开始

> [!IMPORTANT]
> 在 `V10.9.0.4881` 的学生端使用时，遇到脚本提示"拒绝访问"需要**停止学生端根服务**。  
> 如果发现学生端没有自动重启，可以手动重启服务。  
> **不保证功能在其他版本的噢易学生端中均可用。**

### **[点我看工具箱功能演示视频（BiliBili）](https://www.bilibili.com/video/BV12ZgeetEWr)**

> 简单说下我的使用过程，具体如何使用看实际情况，仅供参考。

1. **解除学生端自带的键鼠锁定、断网锁定与远程控制**

   `其他管理 -> 删除键盘锁驱动与控屏程序`  
   等待删除完毕后，可以按任意按键跳过注销脚本的等待，注销完成后重新登录继续下面的步骤。  
   如果想恢复学生端自启动，可在进程管理页重新开启根服务；如果机器太卡，也可手动运行 `sc start MMPC`。

2. **解锁网络限制**

   `其他管理 -> 停止网络管控服务（不可逆）`，或者 `DLL工具 -> 关闭网络管控`。  
   如果老师平时不锁网络可以跳过这一步；如果不需要广播等功能，也可以直接挂起学生端主进程。

3. **配置外置屏幕广播**

   点击任务栏处的学生端，在设置里查看教师机 IP 地址。  
   `广播命令 -> 输入教师机 IP`，然后按 `由教师机 IP 生成广播命令`。  
   如果工具箱获取到的本机 IP 不正确，可以用 `读取已拦截的命令` 自行修改 `#local#` 的值，再粘贴回输入框并手动更新完整命令。

   > 注意：热键按钮目前只注册了全局热键，尚未接入触发逻辑，所以组合键不会真正执行动作。

4. **最后**

   `进程管理 -> 挂起学生端`，至此完成全部配置。

> 可能某些功能上手时会有点抽象（理解理解.jpg）

---

### ✨ 上机实战效果截图

**效果图中老师均使用了全屏广播**，通过工具箱拦截广播命令实现，**无视全屏广播**手动打开窗口广播。

<details>
<summary>点击展开查看截图</summary>

![批注 2024-05-30 172101](https://github.com/ZiHaoSaMa66/OsEasy-ToolBox/assets/134737096/bd62df84-db76-4c0e-a591-c24ea8fdbab2)

![批注 2024-06-13 171855](https://github.com/ZiHaoSaMa66/OsEasy-ToolBox/assets/134737096/7845f270-824f-4399-92f9-2ff6b7e2f3d6)

> 很早就想截了，但是一拖再拖（

</details>

---

### 👀 工具箱界面截图

<details>
<summary>点击展开查看截图</summary>

![1](https://github.com/user-attachments/assets/d9b8b8bf-9a82-4ca7-b0a7-822d230b4910)

![2](https://github.com/user-attachments/assets/9b55ea88-4752-4e13-8be2-3ee4698dbcd0)

![3](https://github.com/user-attachments/assets/0c5d8c07-8538-45ee-8d84-c302ce4e8634)

![4](https://github.com/ZiHaoSaMa66/OsEasy-ToolBox/assets/134737096/3b011ff9-1808-4a26-81e2-89d72bccf383)

![5](https://github.com/user-attachments/assets/3aa601da-56d1-4a5f-9a63-642722c1cb7f)

</details>

---

### 🌈 最后的最后

如果你喜欢这个工具箱，可以点个 ⭐Star⭐，感谢鼓励和支持 💖。

有问题、发现 Bug、提供建议可以提 issue；有兴趣也欢迎开 PR —— 这里的改动门槛是为安全服务的，不是为把人挡在门外。

愿我们的电脑课都不再无聊~🥳
