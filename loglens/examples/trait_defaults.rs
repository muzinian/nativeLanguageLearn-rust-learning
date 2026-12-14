trait Device {
    fn id(&self) -> &str;
    fn label(&self) -> String {
        format!("device: {}", self.id())
    }
}

struct Sensor {
    serial: String,
}
impl Device for Sensor {
    fn id(&self) -> &str {
        &self.serial
    }
}

struct Camera {
    serial: String,
}
impl Device for Camera {
    fn id(&self) -> &str {
        self.serial.as_str()
    }

    fn label(&self) -> String {
        format!("camera: {}", self.id())
    }
}

fn main() {
    let sensor = Sensor {
        serial: "0001".to_string(),
    };
    let camera = Camera {
        serial: "0001".to_string(),
    };

    assert_eq!("device: 0001", sensor.label());
    assert_eq!("camera: 0001", camera.label());
}
