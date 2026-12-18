use ferrotask_core::{ProviderError, SystemProvider, SystemSnapshot};
use iced::futures::{Stream, channel::mpsc};
use std::pin::Pin;
use std::sync::mpsc::{self as control, RecvTimeoutError};
use std::task::{Context, Poll};
use std::thread::{self, JoinHandle};
use std::time::Duration;

type Sample = Result<SystemSnapshot, ProviderError>;

#[derive(Debug)]
enum Command {
    Paused(bool),
    Stop,
}

#[derive(Debug, Clone)]
pub struct Control(control::Sender<Command>);

impl Control {
    pub fn pause(&self, paused: bool) {
        let _ = self.0.send(Command::Paused(paused));
    }
}

pub struct Samples {
    receiver: mpsc::UnboundedReceiver<Sample>,
    control: Control,
    thread: Option<JoinHandle<()>>,
}

impl Stream for Samples {
    type Item = Sample;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Sample>> {
        Pin::new(&mut self.receiver).poll_next(cx)
    }
}

impl Drop for Samples {
    fn drop(&mut self) {
        self.receiver.close();
        let _ = self.control.0.send(Command::Stop);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

pub fn start(
    mut provider: Box<dyn SystemProvider>,
    interval: Duration,
) -> Result<(Control, Samples), ProviderError> {
    let (sender, receiver) = mpsc::unbounded();
    let (commands, incoming) = control::channel();
    let control = Control(commands);
    let thread = thread::Builder::new()
        .name("ferrotask-sampling".into())
        .spawn(move || {
            run(
                provider.as_mut(),
                interval.max(Duration::from_millis(1)),
                &sender,
                &incoming,
            );
        })
        .map_err(|error| ProviderError::Unavailable {
            reason: format!("No se pudo iniciar el muestreo: {error}"),
        })?;
    let samples = Samples {
        receiver,
        control: control.clone(),
        thread: Some(thread),
    };
    Ok((control, samples))
}

fn run(
    provider: &mut dyn SystemProvider,
    interval: Duration,
    sender: &mpsc::UnboundedSender<Sample>,
    commands: &control::Receiver<Command>,
) {
    loop {
        let sample = provider.snapshot();
        if let Err(error) = &sample {
            tracing::warn!(%error, "No se pudo actualizar la muestra");
        }
        if sender.unbounded_send(sample).is_err() {
            break;
        }
        if !wait_for_next(commands, interval) {
            break;
        }
    }
}

fn wait_for_next(commands: &control::Receiver<Command>, interval: Duration) -> bool {
    match commands.recv_timeout(interval) {
        Err(RecvTimeoutError::Timeout) | Ok(Command::Paused(false)) => true,
        Ok(Command::Paused(true)) => loop {
            match commands.recv() {
                Ok(Command::Paused(true)) => (),
                Ok(Command::Paused(false)) => return true,
                Ok(Command::Stop) | Err(_) => return false,
            }
        },
        Ok(Command::Stop) | Err(RecvTimeoutError::Disconnected) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::futures::{StreamExt, executor::block_on};
    use std::sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    };

    struct Fake {
        count: u64,
        stopped: Arc<AtomicBool>,
    }

    impl SystemProvider for Fake {
        fn snapshot(&mut self) -> Sample {
            self.count += 1;
            if self.count == 2 {
                return Err(ProviderError::Unavailable {
                    reason: "Fallo temporal".into(),
                });
            }
            Ok(SystemSnapshot {
                cpu_percent: 20.0,
                processes: Vec::new(),
                memory_total: 100,
                memory_used: self.count,
            })
        }
    }

    impl Drop for Fake {
        fn drop(&mut self) {
            self.stopped.store(true, Ordering::Release);
        }
    }

    #[test]
    fn recovers_after_failure_and_joins_on_receiver_drop() {
        let stopped = Arc::new(AtomicBool::new(false));
        let fake = Fake {
            count: 0,
            stopped: stopped.clone(),
        };
        let (_control, mut samples) = start(Box::new(fake), Duration::from_millis(5)).unwrap();
        let mut next = || block_on(samples.next()).unwrap();
        assert_eq!(next().unwrap().memory_used, 1);
        assert!(matches!(next(), Err(ProviderError::Unavailable { .. })));
        assert_eq!(next().unwrap().memory_used, 3);
        drop(samples);
        assert!(stopped.load(Ordering::Acquire));
    }

    #[test]
    fn pause_blocks_until_resumed_or_stopped() {
        let (tx, rx) = control::channel();
        let control = Control(tx);
        control.pause(true);
        control.pause(false);
        assert!(wait_for_next(&rx, Duration::from_secs(1)));
        control.pause(true);
        control.0.send(Command::Stop).unwrap();
        assert!(!wait_for_next(&rx, Duration::from_secs(1)));
    }
}
