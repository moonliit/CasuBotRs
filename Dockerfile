# ---------- Base stage ----------
FROM ubuntu:24.04 AS base

RUN apt-get update && apt-get install -y \
    ffmpeg \
    ca-certificates \
    curl \
    build-essential \
    pkg-config \
    libssl-dev \
    libopus-dev \
    git \
    gcc \
    make \
    unzip \
    curl \
    && curl -L https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp \
        -o /usr/local/bin/yt-dlp \
    && chmod +x /usr/local/bin/yt-dlp \
    && rm -rf /var/lib/apt/lists/*

ENV RUSTUP_HOME=/usr/local/rustup \
    CARGO_HOME=/usr/local/cargo \
    PATH=/usr/local/cargo/bin:$PATH

RUN curl https://sh.rustup.rs -sSf | sh -s -- -y

# ---------- Dev stage ----------
FROM base AS dev

RUN apt-get update && apt-get install -y \
    file 7zip jq poppler-utils fd-find ripgrep fzf zoxide imagemagick \
    && curl -L https://github.com/neovim/neovim/releases/latest/download/nvim-linux-x86_64.tar.gz \
        | tar xz \
    && mv nvim-linux-x86_64 /opt/nvim \
    && ln -s /opt/nvim/bin/nvim /usr/local/bin/nvim \
    && curl -L https://github.com/sxyazi/yazi/releases/latest/download/yazi-x86_64-unknown-linux-gnu.zip \
        -o /tmp/yazi.zip \
    && unzip /tmp/yazi.zip -d /tmp/yazi \
    && mv /tmp/yazi/yazi-x86_64-unknown-linux-gnu /usr/local/bin/yazi-dir \
    && ln -s /usr/local/bin/yazi-dir/yazi /usr/local/bin/yazi \
    && ln -s /usr/local/bin/yazi-dir/ya /usr/local/bin/ya \
    && chmod +x /usr/local/bin/yazi \
    && chmod +x /usr/local/bin/ya \
    && rm -rf /tmp/yazi \
    && rm -f /tmp/yazi.zip \
    && rm -rf /var/lib/apt/lists/*

RUN rustup toolchain install nightly \
    && rustup component add rustfmt clippy --toolchain nightly \
    && rustup override set nightly

WORKDIR /app
ENV SHELL=/bin/bash
CMD ["bash"]

# ---------- Build stage ----------
FROM base AS builder

WORKDIR /app
COPY Cargo.toml Cargo.lock ./
RUN cargo fetch
COPY src ./src
RUN cargo build --release

# ---------- Runtime stage ----------
FROM ubuntu:24.04 AS runtime

RUN apt-get update && apt-get install -y \
    ffmpeg \
    ca-certificates \
    python3 \
    python3-pip \
    && pip3 install --no-cache-dir yt-dlp \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=builder /app/target/release/CasuBotRs /app/bot
CMD ["./bot"]
