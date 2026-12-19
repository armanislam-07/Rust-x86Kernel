use x86_64::instructions::port::Port;

/*
 *
 *
 *
 *  data is the 0x3F8 (or 0 offset)
 *  +1 Interrupt Enable
 *  +2 FIFO Control (Write)
 *  +3 Line Control
 *  +4 Modem Control
 *  +5 Line Status
 *  +6 Modem Status
 *  +7 Scratch
 */

const COM1: u16 = 0x3F8; // COM1 port
pub struct Serialport {
    data: Port<u8>,
    interrupt_enable: Port<u8>,
    fifo_control: Port<u8>,
    line_control: Port<u8>,
    modem_control: Port<u8>,
    line_status: Port<u8>,
}

impl Serialport {
    pub fn new(base: u16) -> Self {
        Self {
            data: Port::new(base),
            interrupt_enable: Port::new(base + 1),
            fifo_control: Port::new(base + 2),
            line_control: Port::new(base + 3),
            modem_control: Port::new(base + 4),
            line_status: Port::new(base + 5),
        }
    }
    pub fn init(&mut self) {
        unsafe {
            self.interrupt_enable.write(0x00); //disable interrupts
            self.line_control.write(0x80); //sets DLAB (which allows to configure baud rate)
            self.data.write(0x03);
            self.interrupt_enable.write(0x00);
            self.line_control.write(0x03);
            self.fifo_control.write(0xC7);
            self.modem_control.write(0x0B);
        }
    }
    pub fn transmit_ready(&mut self) -> bool {
        unsafe {
            self.line_status.read() & 0x20 != 0 // don't need semicolon here because it returns the
            // expressions value
        }
    }

    pub fn write_byte(&mut self, byte: u8) {
        while !self.transmit_ready() {
            core::hint::spin_loop(); // inf loop until ready to transmit
        }
        unsafe {
            self.data.write(byte);
        }
    }
    pub fn write_str(&mut self, message: &str) {
        for byte in message.bytes() {
            if byte == b'\n' {
                self.write_byte(b'\r'); //put cursor to beginning 
            }
            self.write_byte(byte);
        }
    }
}

pub fn init() -> Serialport {
    let mut serial = Serialport::new(COM1);
    serial.init();
    serial
}
