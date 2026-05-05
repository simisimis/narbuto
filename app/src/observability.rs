use opentelemetry::trace::TracerProvider as _;
use opentelemetry_appender_tracing::layer::OpenTelemetryTracingBridge;
use opentelemetry_otlp::WithExportConfig;
use opentelemetry_sdk::{
    logs::SdkLoggerProvider,
    trace::SdkTracerProvider,
};
use thiserror::Error;
use tracing::Level;
use tracing_subscriber::{
    EnvFilter,
    fmt,
    layer::SubscriberExt,
    util::{SubscriberInitExt, TryInitError},
};

use crate::config::{LogFormat, LogLevel, LoggingConfig};

#[derive(Debug, Error)]
pub enum ObservabilityError {
    #[error("failed to initialize tracing subscriber")]
    TracingInit {
        #[source]
        source: TryInitError,
    },
    #[error("failed to initialize OTLP trace exporter")]
    OtlpTraceExporter {
        #[source]
        source: opentelemetry_otlp::ExporterBuildError,
    },
    #[error("failed to initialize OTLP log exporter")]
    OtlpLogExporter {
        #[source]
        source: opentelemetry_otlp::ExporterBuildError,
    },
}

type Result<T> = std::result::Result<T, ObservabilityError>;

pub fn init_logging(config: &LoggingConfig) -> Result<()> {
    let level = match config.level {
        LogLevel::Error => Level::ERROR,
        LogLevel::Warn => Level::WARN,
        LogLevel::Info => Level::INFO,
        LogLevel::Debug => Level::DEBUG,
        LogLevel::Trace => Level::TRACE,
    };

    let env_filter = EnvFilter::builder()
        .with_default_directive(level.into())
        .from_env_lossy();

    if let Some(endpoint) = config.otlp_endpoint.as_deref() {
        let span_exporter = opentelemetry_otlp::SpanExporter::builder()
            .with_http()
            .with_endpoint(endpoint)
            .build()
            .map_err(|source| ObservabilityError::OtlpTraceExporter { source })?;

        let tracer_provider = SdkTracerProvider::builder()
            .with_batch_exporter(span_exporter)
            .build();
        let tracer = tracer_provider.tracer("narbuto");

        let log_exporter = opentelemetry_otlp::LogExporter::builder()
            .with_http()
            .with_endpoint(endpoint)
            .build()
            .map_err(|source| ObservabilityError::OtlpLogExporter { source })?;

        let logger_provider = SdkLoggerProvider::builder()
            .with_batch_exporter(log_exporter)
            .build();

        let init_result = match config.format {
            LogFormat::Text => tracing_subscriber::registry()
                .with(env_filter)
                .with(fmt::layer().with_target(false).compact())
                .with(tracing_opentelemetry::layer().with_tracer(tracer.clone()))
                .with(OpenTelemetryTracingBridge::new(&logger_provider))
                .try_init(),
            LogFormat::Json => tracing_subscriber::registry()
                .with(env_filter)
                .with(fmt::layer().with_target(false).json())
                .with(tracing_opentelemetry::layer().with_tracer(tracer))
                .with(OpenTelemetryTracingBridge::new(&logger_provider))
                .try_init(),
        };

        return init_result.map_err(|source| ObservabilityError::TracingInit { source });
    }

    let init_result = match config.format {
        LogFormat::Text => tracing_subscriber::registry()
            .with(env_filter)
            .with(fmt::layer().with_target(false).compact())
            .try_init(),
        LogFormat::Json => tracing_subscriber::registry()
            .with(env_filter)
            .with(fmt::layer().with_target(false).json())
            .try_init(),
    };

    init_result.map_err(|source| ObservabilityError::TracingInit { source })
}
