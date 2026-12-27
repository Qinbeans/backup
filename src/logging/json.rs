//! Lines of JSON: flat, with the same fields first on each.

use std::fmt::Debug;
use std::io::Write;

use jiff::Timestamp;
use serde_json::{Map, Value};
use tracing::field::{Field, Visit};
use tracing::{Event, Level, Subscriber};
use tracing_appender::non_blocking::NonBlocking;
use tracing_subscriber::Layer;
use tracing_subscriber::layer::Context;
use uuid::Uuid;

use super::context;

/// What is on every line.
#[derive(Clone, Debug)]
pub struct Stamp {
    service: &'static str,
    session: Uuid,
}

impl Stamp {
    pub fn new(service: &'static str, session: Uuid) -> Self {
        Self { service, session }
    }

    /// The start of a line, to which its own fields are added.
    pub fn fields(&self, level: Level) -> Map<String, Value> {
        let mut line = Map::new();
        let mut put = |name: &str, value: Value| line.insert(name.into(), value);
        put("ts", format!("{:.3}", Timestamp::now()).into());
        put("level", level.as_str().to_lowercase().into());
        put("service", self.service.into());
        put("version", env!("CARGO_PKG_VERSION").into());
        put("session_id", self.session.to_string().into());
        if let Some((raid, step)) = context::raid() {
            put("raid_id", raid.to_string().into());
            put("step", step.into());
        }
        line
    }
}

/// Puts events in the channel of the thread that writes the file.
pub struct JsonLayer {
    stamp: Stamp,
    writer: NonBlocking,
}

impl JsonLayer {
    pub fn new(stamp: Stamp, writer: NonBlocking) -> Self {
        Self { stamp, writer }
    }
}

impl<S: Subscriber> Layer<S> for JsonLayer {
    fn on_event(&self, event: &Event<'_>, _: Context<'_, S>) {
        let mut line = self.stamp.fields(*event.metadata().level());
        event.record(&mut Fields(&mut line));
        // It cannot fail, only drop the line, which is counted.
        let _ = self.writer.clone().write_all(&to_line(line));
    }
}

pub fn to_line(fields: Map<String, Value>) -> Vec<u8> {
    let mut line = Value::Object(fields).to_string().into_bytes();
    line.push(b'\n');
    line
}

struct Fields<'a>(&'a mut Map<String, Value>);

impl Fields<'_> {
    fn put(&mut self, field: &Field, value: impl Into<Value>) {
        self.0.insert(field.name().into(), value.into());
    }
}

impl Visit for Fields<'_> {
    fn record_f64(&mut self, field: &Field, value: f64) {
        // An f32 arrives widened, as 0.07999999821186066 where 0.08 was meant.
        let short = value as f32;
        let exact = f64::from(short) == value;
        let meant = exact.then(|| short.to_string().parse().ok()).flatten();
        self.put(field, meant.unwrap_or(value));
    }
    fn record_i64(&mut self, field: &Field, value: i64) {
        self.put(field, value);
    }
    fn record_u64(&mut self, field: &Field, value: u64) {
        self.put(field, value);
    }
    fn record_bool(&mut self, field: &Field, value: bool) {
        self.put(field, value);
    }
    fn record_str(&mut self, field: &Field, value: &str) {
        self.put(field, value);
    }
    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        self.put(field, format!("{value:?}"));
    }
}
