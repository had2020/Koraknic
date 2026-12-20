use Koraknic::unix_manager::Manager;
use Koraknic::unix_worker::WorkSession;
use std::thread;
use std::time::Duration;

fn main() {
    println!("Starting multi-machine integration example [2 devices]...");
    println!("Simulating cluster network topology:");
    println!("  - Machine A: Manager (listening)");
    println!("  - Machine B: Worker 1 (connecting)\n");

    let manager_thread = thread::spawn(|| {
        println!("[Machine A] Manager starting up...");
        Manager::startup(8080);
    });

    let worker1_thread = thread::spawn(|| {
        println!("[Machine B] Worker 1 initializing...");
        let ip_addr: (u8, u8, u8, u8, u16) = (127, 0, 0, 1, 8080);
        println!("  [Machine B] Connecting to Manager...");

        let session = WorkSession::new(ip_addr);
        match session.conn() {
            Ok(()) => {
                println!("  [Machine B] Successfully connected to Manager!");
            }
            Err(e) => {
                println!("  [Machine B] Connection failed: {:?}", e);
            }
        }
    });

    let _ = worker1_thread.join();

    thread::sleep(Duration::from_secs(2));

    drop(manager_thread);
}
