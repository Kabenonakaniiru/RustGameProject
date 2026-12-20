FROM mcr.microsoft.com/devcontainers/rust:1

ENV TZ=Asia/Tokyo

# WSLg/GUI表示およびeframe/winitに必要なシステムライブラリ + 日本語IME(fcitx5-mozc)環境
RUN apt-get update && export DEBIAN_FRONTEND=noninteractive \
    && apt-get -y install --no-install-recommends \
        pkg-config \
        libx11-dev \
        libxcursor-dev \
        libxrandr-dev \
        libxi-dev \
        libxinerama-dev \
        libxfixes-dev \
        libxkbcommon-x11-dev \
        libasound2-dev \
        libudev-dev \
        libwayland-dev \
        libxkbcommon-dev \
        libegl1-mesa-dev \
        libgl1 \
        libglx-mesa0 \
        mesa-vulkan-drivers \
        fonts-ipafont \
        fonts-ipafont-gothic \
        fonts-noto-cjk \
        fcitx5 \
        fcitx5-mozc \
        dbus-x11 \
        gnome-keyring \
        im-config \
        locales \
        gh \
    && sed -i -e 's/# ja_JP.UTF-8 UTF-8/ja_JP.UTF-8 UTF-8/' /etc/locale.gen \
    && locale-gen \
    && apt-get clean && rm -rf /var/lib/apt/lists/*

# 日本語IME（fcitx5-mozc）の既定プロファイル・ホットキー設定および環境変数の配備
RUN mkdir -p /etc/skel/.config/fcitx5/conf \
    && printf "[Groups/0]\nName=Default\nDefault Layout=jp\nDefaultIM=mozc\n\n[Groups/0/Items/0]\nName=keyboard-jp\nLayout=\n\n[Groups/0/Items/1]\nName=keyboard-us\nLayout=\n\n[Groups/0/Items/2]\nName=mozc\nLayout=\n\n[GroupOrder]\n0=Default\n" > /etc/skel/.config/fcitx5/profile \
    && printf "[Hotkey]\nEnumerateWithTriggerKeys=True\nEnumerateForwardKeys=\nEnumerateBackwardKeys=\nEnumerateSkipFirst=False\n\n[Hotkey/TriggerKeys]\n0=Zenkaku_Hankaku\n1=Hiragana_Katakana\n2=Control+space\n3=Shift+space\n4=Alt+grave\n" > /etc/skel/.config/fcitx5/config \
    && printf "[/]\nPerScreenDPI=True\nFont=Noto Sans CJK JP 12\nMenuFont=Noto Sans CJK JP 12\nTrayFont=Noto Sans CJK JP 10\n" > /etc/skel/.config/fcitx5/conf/classicui.conf \
    && printf "[/]\nUseOnTheSofPreedit=False\n" > /etc/skel/.config/fcitx5/conf/xim.conf \
    && printf 'export GTK_IM_MODULE=fcitx\nexport QT_IM_MODULE=fcitx\nexport XMODIFIERS=@im=fcitx\nexport DBUS_SESSION_BUS_ADDRESS="unix:path=/tmp/dbus-session-vscode.sock"\n' > /etc/profile.d/fcitx5-ime.sh \
    && chmod +x /etc/profile.d/fcitx5-ime.sh

# Windows向けクロスコンパイルターゲット
RUN rustup target add x86_64-pc-windows-msvc

# Cargo ツール群（Windowsクロスビルド用、ライセンス調査用）
RUN cargo install cargo-xwin cargo-license \
    && chmod -R g+w /usr/local/cargo/registry

# ボリュームマウント時に親ディレクトリが root 所有で作られるのを防ぐため事前に vscode 所有で作成
RUN mkdir -p \
        /home/vscode/.local/bin \
        /home/vscode/.local/share/keyrings \
        /home/vscode/.config/git \
        /home/vscode/.config/gh \
        /home/vscode/.gemini/config/skills \
        /home/vscode/.gemini/antigravity-cli \
        /home/vscode/.shell-history \
        /home/vscode/.shell-config \
    && chown -R vscode:vscode \
        /home/vscode/.local \
        /home/vscode/.config \
        /home/vscode/.gemini \
        /home/vscode/.shell-history \
        /home/vscode/.shell-config

WORKDIR /workspace
