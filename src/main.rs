fn main() {
    // Image
    let image_width: i32 = 256;
    let image_height: i32 = 256;

    // Render
    println!("P3\n{} {}\n255", image_width, image_height);

    for j in 0..image_height {
        eprintln!("Scanlines remaining: {}", image_height - j);
        for i in 0..image_width {
            let r: f64 = f64::from(i) / (image_width - 1) as f64;
            let g: f64 = f64::from(j) / (image_height - 1) as f64;
            let b: f64 = 0.0;

            let ir: i32 = (255.99 * r) as i32;
            let ig: i32 = (255.99 * g) as i32;
            let ib: i32 = (255.99 * b) as i32;

            // Write the translated [0,255] value of each color component.
            //println!("{} {} {}", ir, ig, ib);
        }
    }
    eprintln!("Done.");
}
