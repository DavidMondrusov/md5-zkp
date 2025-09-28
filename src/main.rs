use md5;
use rand::Rng;
use std::fs::File;
use std::io::Write;
use std::process::Command;
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        println!("Usage: cargo run -- <size of preimage less than 56> ");
        return;
    }

    let pre_image_size: usize = match args[1].parse() {
        Ok(v) => v,
        Err(_) => {
            println!("Error: argument must be valid u8");
            return;
        }
    };

    if pre_image_size > 55 {
        println!("Error: argument must lower than 56");
        return;
    }    

    let mut pre_image = vec![0u8; pre_image_size]; 
    for elmt in &mut pre_image {
        *elmt = rand::thread_rng().gen_range(0..=255);
    }
    
    let digest = md5::compute(&pre_image);
    let digest_bytes: [u8; 16] = digest.0;

    println!("Pre-image: {:?}", pre_image);
    println!("Hash: {:?}", digest_bytes);

   
    match make_pin(&pre_image, digest_bytes) {
        Ok(_) => println!("PIN file written successfully."),
        Err(e) => eprintln!("Error writing PIN file: {}", e),
    }

    match make_vin(digest_bytes) {
        Ok(_) => println!("VIN file written successfully."),
        Err(e) => eprintln!("Error writing VIN file: {}", e),
    }

    let setup = Command::new("circ")
        .arg("md5.zok")
        .arg("r1cs")
        .arg("--action")
        .arg("setup")
        .output()
        .expect("Failed to run circ setup");

    println!("Stdout: {}", String::from_utf8_lossy(&setup.stdout));
    println!("Stderr: {}", String::from_utf8_lossy(&setup.stderr));
 
     let prove = Command::new("zk")
        .arg("--inputs")
        .arg("md5.zok.pin")
        .arg("--action")
        .arg("prove")
        .output()
        .expect("Failed to run zk prove");

    println!("Stdout: {}", String::from_utf8_lossy(&prove.stdout));
    println!("Stderr: {}", String::from_utf8_lossy(&prove.stderr));

     let verify = Command::new("zk")
        .arg("--inputs")
        .arg("md5.zok.vin")
        .arg("--action")
        .arg("verify")
        .output()
        .expect("Failed to run zk verfiy");

    println!("Stdout: {}", String::from_utf8_lossy(&verify.stdout));
    println!("Stderr: {}", String::from_utf8_lossy(&verify.stderr));
}

fn make_pin(pre_image: &[u8], hash: [u8; 16]) -> std::io::Result<()> {
    let mut pin_file = File::create("md5.zok.pin")?;

    writeln!(pin_file, "(set_default_modulus 52435875175126190479447740508185965837690552500527637822603658699938581184513")?;

    writeln!(pin_file, "(let (")?;

    for (index, elmt) in pre_image.iter().enumerate() {
        writeln!(pin_file, "(pre_image.{} #x{:x})", index, elmt)?;
    }

    for (index, elmt) in hash.iter().enumerate() {
        writeln!(pin_file, "(expected.{} #x{:x})", index, elmt)?;
    }

    writeln!(pin_file, ") false")?;

    writeln!(pin_file, "))")?;
    Ok(())
}

fn make_vin(hash: [u8; 16]) -> std::io::Result<()> {
    let mut vin_file = File::create("md5.zok.vin")?;
    
    writeln!(vin_file, "(set_default_modulus 52435875175126190479447740508185965837690552500527637822603658699938581184513")?;

    writeln!(vin_file, "(let (")?;

    for (index, elmt) in hash.iter().enumerate() {
        writeln!(vin_file, "(expected.{} #x{:x})", index, elmt)?;
    }

    writeln!(vin_file, ") false")?;

    writeln!(vin_file, "))")?;
    Ok(())
}

