fn main() -> Result<(), Box<dyn std::error::Error>> {
    tonic_build::configure()
        .build_server(false)
        .compile(&["../shared/proto/telemetry.proto"], &["../shared/proto"])?;
    Ok(())
}
