use actix_web::{get, post, web, App, HttpResponse, HttpServer, Responder};
use actix_cors::Cors;
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use rppal::gpio::{Gpio, OutputPin, Level};

// GPIO Pin assignments (adjust these to your actual pin numbers)
const PIN_MOTOR: u8 = 17;
const PIN_UVA: u8 = 27;
const PIN_UVB: u8 = 22;
const PIN_UVC: u8 = 23;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct DeviceState {
    motor: bool,    // true = LOW (device running), false = HIGH (off)
    uva: bool,
    uvb: bool,
    uvc: bool,
}

struct AppState {
    devices: Mutex<DeviceState>,
    gpio_motor: Mutex<OutputPin>,
    gpio_uva: Mutex<OutputPin>,
    gpio_uvb: Mutex<OutputPin>,
    gpio_uvc: Mutex<OutputPin>,
}

#[derive(Deserialize)]
struct ToggleRequest {
    device: String,  // "motor", "uva", "uvb", or "uvc"
    state: bool,     // true = LOW, false = HIGH
}

// Get current device states
#[get("/api/status")]
async fn get_status(data: web::Data<AppState>) -> impl Responder {
    let devices = data.devices.lock().unwrap();
    HttpResponse::Ok().json(&*devices)
}

// Toggle a device on/off
#[post("/api/toggle")]
async fn toggle_device(
    data: web::Data<AppState>,
    req: web::Json<ToggleRequest>,
) -> impl Responder {
    let mut devices = data.devices.lock().unwrap();
    
    let level = if req.state { Level::Low } else { Level::High };
    
    match req.device.as_str() {
        "motor" => {
            data.gpio_motor.lock().unwrap().write(level);
            devices.motor = req.state;
        }
        "uva" => {
            data.gpio_uva.lock().unwrap().write(level);
            devices.uva = req.state;
        }
        "uvb" => {
            data.gpio_uvb.lock().unwrap().write(level);
            devices.uvb = req.state;
        }
        "uvc" => {
            data.gpio_uvc.lock().unwrap().write(level);
            devices.uvc = req.state;
        }
        _ => return HttpResponse::BadRequest().json("Invalid device"),
    }
    
    HttpResponse::Ok().json(&*devices)
}

// Get camera frame as base64 JPEG
#[get("/api/camera")]
async fn get_camera_frame() -> impl Responder {
    match capture_frame() {
        Ok(base64_image) => HttpResponse::Ok().json(serde_json::json!({
            "image": base64_image
        })),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": format!("Camera error: {}", e)
        })),
    }
}

fn capture_frame() -> Result<String, Box<dyn std::error::Error>> {
    use v4l::Device;
    use v4l::io::traits::CaptureStream;
    use image::ImageFormat;
    use std::io::Cursor;
    use base64::{Engine as _, engine::general_purpose};
    
    // Open camera device (usually /dev/video0)
    let dev = Device::new(0)?;
    
    // Create a stream to capture frames
    let mut stream = v4l::io::mmap::Stream::new(&dev, v4l::buffer::Type::VideoCapture)?;
    
    // Capture one frame
    let (buf, _meta) = stream.next()?;
    
    // Convert to JPEG and encode as base64
    let img = image::load_from_memory(buf)?;
    let mut buffer = Cursor::new(Vec::new());
    img.write_to(&mut buffer, ImageFormat::Jpeg)?;
    
    Ok(general_purpose::STANDARD.encode(buffer.into_inner()))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("Initializing GPIO pins...");
    
    let gpio = Gpio::new().expect("Failed to initialize GPIO");
    
    // Initialize GPIO pins as outputs, set to HIGH (off) initially
    let mut motor_pin = gpio.get(PIN_MOTOR).unwrap().into_output();
    let mut uva_pin = gpio.get(PIN_UVA).unwrap().into_output();
    let mut uvb_pin = gpio.get(PIN_UVB).unwrap().into_output();
    let mut uvc_pin = gpio.get(PIN_UVC).unwrap().into_output();
    
    motor_pin.set_high();
    uva_pin.set_high();
    uvb_pin.set_high();
    uvc_pin.set_high();
    
    let app_state = web::Data::new(AppState {
        devices: Mutex::new(DeviceState {
            motor: false,
            uva: false,
            uvb: false,
            uvc: false,
        }),
        gpio_motor: Mutex::new(motor_pin),
        gpio_uva: Mutex::new(uva_pin),
        gpio_uvb: Mutex::new(uvb_pin),
        gpio_uvc: Mutex::new(uvc_pin),
    });
    
    println!("Starting server on 0.0.0.0:8080...");
    
    HttpServer::new(move || {
        let cors = Cors::permissive(); // Allow all origins for development
        
        App::new()
            .wrap(cors)
            .app_data(app_state.clone())
            .service(get_status)
            .service(toggle_device)
            .service(get_camera_frame)
    })
    .bind(("0.0.0.0", 8080))?
    .run()
    .await
}