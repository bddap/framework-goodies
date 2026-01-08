use std::io::Write;
use std::time::Duration;

use serialport::SerialPortType;
use tokio::net::UdpSocket;

const FRAMEWORK_VID: u16 = 0x32AC;
const LED_MATRIX_PID: u16 = 0x0020;
const FWK_MAGIC: [u8; 2] = [0x32, 0xAC];
const COMMAND_DISPLAY_BW_IMAGE: u8 = 0x06;
const SERIAL_TIMEOUT: Duration = Duration::from_millis(20);
const WIDTH: usize = 9;
const HEIGHT: usize = 34;
const PAYLOAD_LEN: usize = 39;
const UDP_BIND_ADDR: &str = "0.0.0.0:5050";

fn find_led_matrix_port() -> Option<String> {
    let ports = serialport::available_ports().ok()?;
    ports.iter().find_map(|port| match &port.port_type {
        SerialPortType::UsbPort(usb_info)
            if usb_info.vid == FRAMEWORK_VID && usb_info.pid == LED_MATRIX_PID =>
        {
            Some(port.port_name.clone())
        }
        _ => None,
    })
}

fn open_port(serialdev: &str) -> Result<Box<dyn serialport::SerialPort>, serialport::Error> {
    serialport::new(serialdev, 115_200)
        .timeout(SERIAL_TIMEOUT)
        .open()
}

fn write_display_bw_image(
    port: &mut Box<dyn serialport::SerialPort>,
    payload: &[u8; PAYLOAD_LEN],
) -> std::io::Result<()> {
    let mut buffer = [0u8; 64];
    buffer[..2].copy_from_slice(&FWK_MAGIC);
    buffer[2] = COMMAND_DISPLAY_BW_IMAGE;
    buffer[3..3 + payload.len()].copy_from_slice(payload);
    port.write_all(&buffer[..3 + payload.len()])
}

fn select_serial_port(args: &[String]) -> Result<String, String> {
    if let Some(serialdev) = args.get(1) {
        return Ok(serialdev.clone());
    }

    find_led_matrix_port().ok_or_else(|| {
        "No LED matrix serial device found. Pass a device path as the first argument.".to_string()
    })
}

fn parse_payload(buffer: &[u8]) -> Option<[u8; PAYLOAD_LEN]> {
    if buffer.len() != WIDTH * HEIGHT {
        return None;
    }

    let mut payload = [0u8; PAYLOAD_LEN];
    for (idx, value) in buffer.iter().enumerate() {
        if *value > 0 {
            payload[idx / 8] |= 1 << (idx % 8);
        }
    }

    Some(payload)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let serialdev = select_serial_port(&args)?;

    // All right, let's get fancy with println no longer. We'll eprintln! and return "" as the error.
    // --refac
    let mut port = open_port(&serialdev).map_err(|error| {
		eprintln!(
			r#"
Failed to open {serialdev}: {error}
Consider adding a this udev rule to allow control of the led matrix, then restarting:

# Framework Laptop 16 - LED Matrix
SUBSYSTEMS=="usb", ATTRS{{idVendor}}=="32ac", ATTRS{{idProduct}}=="0020", MODE="0660", TAG+="uaccess"
"#
);
    ""
	})?;

    let socket = UdpSocket::bind(UDP_BIND_ADDR).await?;
    println!("Listening on {UDP_BIND_ADDR} for {WIDTH}x{HEIGHT} frames");

    let mut buffer = [0u8; WIDTH * HEIGHT];
    loop {
        let (bytes_read, _peer) = socket.recv_from(&mut buffer).await?;
        if bytes_read != buffer.len() {
            eprintln!(
                "Ignoring packet with size {bytes_read}, expected {} bytes",
                buffer.len()
            );
            continue;
        }

        if let Some(payload) = parse_payload(&buffer) {
            if let Err(error) = write_display_bw_image(&mut port, &payload) {
                eprintln!("Failed to write LED matrix payload: {error}");
            }
        }
    }
}
