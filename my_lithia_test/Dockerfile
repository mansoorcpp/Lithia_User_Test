FROM rust:latest

# Install system dependencies for Druid / GTK
RUN apt-get update && apt-get install -y \
    git \
    pkg-config \
    build-essential \
    libgtk-3-dev \
    libpango1.0-dev \
    libcairo2-dev \
    libgdk-pixbuf-2.0-dev \
    libglib2.0-dev \
    libatk1.0-dev \
    && rm -rf /var/lib/apt/lists/*

# Clone repository
WORKDIR /opt

RUN git clone https://github.com/mansoorcpp/Lithia_User_Test.git

# Move into project
WORKDIR /opt/Lithia_User_Test/my_lithia_test

# Download dependencies
RUN cargo fetch

# Build once so crates are cached
RUN cargo build

CMD ["/bin/bash"]