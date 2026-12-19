
use ssh_watch_rs::scheduler::summary_interval;
use ssh_watch_rs::scheduler::run_scheduler;
use tokio::sync::mpsc;
use tokio::time::{advance, Duration};

// SC01
#[test]
fn sc01_sixty_minute_interval_should_equal_3600_seconds() {
    let interval = summary_interval(60);

    assert_eq!(interval, Duration::from_secs(3600));
}

// SC02
#[test]
fn sc02_thirty_minute_interval_should_equal_1800_seconds() {
    let interval = summary_interval(30);

    assert_eq!(interval, Duration::from_secs(1800));
}

// SC03
#[test]
fn sc03_five_minute_interval_should_equal_300_seconds() {
    let interval = summary_interval(5);

    assert_eq!(interval, Duration::from_secs(300));
}

// SC04
#[test]
fn sc04_one_minute_interval_should_equal_60_seconds() {
    let interval = summary_interval(1);

    assert_eq!(interval, Duration::from_secs(60));
}

// SC05
#[test]
fn sc05_interval_should_not_be_zero() {
    let interval = summary_interval(0);

    assert!(interval > Duration::ZERO);
}

// SC06
#[test]
fn sc06_interval_should_preserve_custom_duration() {
    let interval = summary_interval(120);

    assert_eq!(interval, Duration::from_secs(7200));
}


// SC07
#[tokio::test(start_paused = true)]
async fn sc07_scheduler_should_trigger_after_interval() {
    let (tx, mut rx) = mpsc::channel(10);

    tokio::spawn(async move {
        run_scheduler(Duration::from_secs(60), tx).await;
    });

    // Berikan kesempatan scheduler melakukan polling.
    tokio::task::yield_now().await;

    advance(Duration::from_secs(60)).await;

    tokio::task::yield_now().await;

    assert!(rx.try_recv().is_ok());
}

// SC08
#[tokio::test(start_paused = true)]
async fn sc08_scheduler_should_trigger_repeatedly() {
    let (tx, mut rx) = mpsc::channel(10);

    tokio::spawn(async move {
        run_scheduler(Duration::from_secs(60), tx).await;
    });

    tokio::task::yield_now().await;

    advance(Duration::from_secs(60)).await;
    tokio::task::yield_now().await;

    assert!(rx.try_recv().is_ok());

    advance(Duration::from_secs(60)).await;
    tokio::task::yield_now().await;

    assert!(rx.try_recv().is_ok());

    advance(Duration::from_secs(60)).await;
    tokio::task::yield_now().await;

    assert!(rx.try_recv().is_ok());

    assert!(rx.try_recv().is_err());
}

// SC09
#[tokio::test(start_paused = true)]
async fn sc09_scheduler_should_not_trigger_before_interval() {
    let (tx, mut rx) = mpsc::channel(10);

    tokio::spawn(async move {
        run_scheduler(Duration::from_secs(60), tx).await;
    });

    // tokio::task::yield_now().await;

    advance(Duration::from_secs(59)).await;
    tokio::task::yield_now().await;

    assert!(rx.try_recv().is_err());
}

// SC10
#[tokio::test(start_paused = true)]
async fn sc10_scheduler_should_stop_when_receiver_is_dropped() {
    let (tx, rx) = mpsc::channel(10);

    drop(rx);

    run_scheduler(Duration::from_secs(60), tx).await;
}