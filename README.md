# 简介

hyprland 的扩展程序

## usage

```
Usage: 
    - workspace [num>=0]
    - movetoworkspacesilent [num>=0]
```

- `workspace`: 当前显示器内切换
- `movetoworkspacesilent`: 当前显示器内移动

# 开发文档

[开发文档](https://docs.rs/hyprland/latest/hyprland/)


# 版本兼容

`Hyprland 0.54.2` 或 相近版本

# 安装

- 编译: `cargo build --release`
- 安装: `cp ./target/release/hypr-ext ~/bin`
- 运行: `./target/release/hypr-ext xxx`
- hyprland.conf
    ```conf
    $workspace=exec,~/bin/hypr-ext workspace
    bind=$MOD,1,$workspace 1
    bind=$MOD,2,$workspace 2
    $move=exec,~/bin/hypr-ext movetoworkspacesilent
    bind=$MOD SHIFT,1,$move 1
    bind=$MOD SHIFT,2,$move 2
    ```
