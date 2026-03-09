# Start with a newer Rust image
FROM rust:latest

# Create a new directory for our application
WORKDIR /usr/src/app

# Copy the manifest files
COPY Cargo.toml ./

# Create a dummy src/main.rs to build dependencies
RUN mkdir src && \
    echo "fn main() {}" > src/main.rs

# Build dependencies - this will be cached if dependencies don't change
RUN cargo build --release

# Remove the dummy src directory
RUN rm -rf src

# Now copy your actual source code
COPY src/ ./src/

# Build the actual application
RUN cargo build --release && \
    ls -la target/release/

# Set environment variable for better Rust logging
ENV RUST_BACKTRACE=1
ENV RUST_LOG=debug

# Use the full path to the binary and run with exec form
CMD ["/usr/src/app/target/release/dot_product"]