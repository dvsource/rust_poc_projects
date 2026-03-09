# Use the official Rust image as the base
FROM rust:1.72-slim

# Set the working directory inside the container
WORKDIR /app

# Copy the Cargo.toml and Cargo.lock files
COPY Cargo.toml Cargo.lock ./

# Copy the source code
COPY src ./src

# Build the application
RUN cargo build --release

# Use a lightweight image for the final stage
FROM debian:bullseye-slim

# Set the working directory inside the container
WORKDIR /app

# Copy the compiled binary from the build stage
COPY --from=0 /app/target/release/helloworld .

# Expose the port if your app serves HTTP
# EXPOSE 8080 (Uncomment this if your app uses a specific port)

# Set the binary as the default command
CMD ["./helloworld"]
