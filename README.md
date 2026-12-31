# Breeze

Breeze 是 HGSpace-Studio（中文：哈格蟹工作室）打造的跨平台桌面浏览器。Bree 是 Breeze 的自主浏览器内核项目。

第 13 轮错误页收口：

- 4xx 和 5xx 状态生成明确的 Bree 错误页
- 不再把失败响应伪装成正常页面
- HTTP 状态码回归测试通过
- 9 个 Rust 内核测试全部通过
- 最新 release 二进制已安装到用户应用目录

- 解码 `&amp;`、`&lt;`、`&gt;`、`&quot;`、`&#39;`、`&nbsp;`
- 文本换行按 Unicode 字符计量，不再按 UTF-8 字节数计量
- 中文和非 ASCII 文本布局更稳定
- 新增实体和 Unicode 回归测试
- 8 个 Rust 内核测试全部通过

- 支持 `Content-Encoding: gzip`
- 支持 `Content-Encoding: deflate`
- 解压后再进入 Bree HTML/DOM/CSS 管线
- 解压结果继续受 8 MiB 上限保护
- 新增 gzip 回归测试
- 7 个 Rust 内核测试全部通过

- 原生内存导航栈
- Alt+Left 返回上一页
- Alt+Right 前进到下一页
- 成功导航后更新历史
- 前进后退不重复插入历史
- 网络失败显示错误页且不污染历史
- release 构建通过，运行期间无错误输出

- 支持 301、302、303、307、308
- 支持绝对和相对 Location
- 最多跟随 5 次重定向
- 超过上限返回 Bree 错误页，避免循环跳转
- release 构建和启动回归通过

- 提取 HTML 内 `<style>` 内容
- 支持元素 `style="..."` 内联声明
- 支持逗号分隔选择器
- 修复带空格的引号属性解析
- 新增页面作者样式回归测试
- 6 个 Rust 内核测试全部通过

- 修复请求行和响应分隔符的 CRLF 处理
- 支持 HTTP/1.1 chunked 响应解码
- 支持 Content-Length 响应截断
- 修复缺失闭合标签和异常嵌套的 DOM 恢复
- 新增 chunked 响应与异常 HTML 回归测试
- 5 个 Rust 内核测试全部通过

- 页面网络加载移到后台线程，SDL 窗口不会被网络请求阻塞
- HTTP 和 HTTPS socket 读写均有 12 秒超时
- 单次响应限制为 8 MiB，避免异常页面耗尽内存
- 网络失败回到 Bree 错误页，不终止桌面进程
- 页面状态只在主线程收到后台结果后替换
- release 二进制启动回归通过

- DOM 布局树保留元素结构
- 鼠标坐标命中链接盒子
- 支持绝对 URL 和相对 URL 解析
- 点击链接通过 Bree HTTP/HTTPS 层加载新页面
- 页面加载后替换 DOM、布局和绘制命令
- 点击命中和 URL 解析测试通过

- Rust TCP 连接
- Rust TLS 客户端握手
- 公共根证书验证
- HTTP/1.1 over TLS 请求和响应解析
- `http://` 与 `https://` 统一页面加载入口
- 非支持协议错误处理

第 3 轮能力：

- SDL2 跨平台窗口与事件循环
- 地址栏文字输入、删除和回车导航
- Bree 自己生成的 DOM、样式、布局和 PaintCommand 驱动绘制
- 自研 5x7 像素字形
- 鼠标滚轮页面滚动
- HTML 响应进入 Bree 解析和绘制流程

第 1、2 轮内核能力：

- 自研 URL 与导航历史
- 自研 HTML 词法处理与 DOM 树
- 自研 CSS 基础规则和选择器
- 自研样式系统、盒模型基础和块流布局
- 自研 PaintCommand 绘制命令树
- 3 个 Rust 内核测试和协议路由测试通过

源码位于 [kernel/src/lib.rs](kernel/src/lib.rs)，原生前端位于 [kernel/src/bin/breeze-native.rs](kernel/src/bin/breeze-native.rs)。

检查和构建：

```bash
cd kernel
cargo test
cargo build --release --bin breeze-native
```

自主内核 Linux 二进制：

```bash
./dist/Breeze-native-linux-x64/Breeze
```

当前自主内核仍是原创 MVP：支持基础 HTML、CSS、布局、绘制、HTTP、HTTPS 和滚动。完整 JavaScript、图片解码、复杂 CSS、字体 shaping、GPU 合成、链接命中以及 Windows/macOS 原生后端仍在后续轮次实现。旧 Chromium 版本已从用户安装目录卸载。
