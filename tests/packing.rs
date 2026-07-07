use rand::{RngExt, SeedableRng};

#[test]
fn test_packing_existing() {
    use image_atlas::packing_existing::{RequestRect, solve};

    let mut rng = rand::rngs::Xoshiro256PlusPlus::seed_from_u64(0);
    let items = (0..1024)
        .map(|i| RequestRect {
            id: i,
            width: rng.random_range(1..=16),
            height: rng.random_range(1..=16),
        })
        .collect::<Vec<_>>();

    let bin_width = 64;
    let bin_height = 64;
    let max_bin_len = 24;

    let start = std::time::Instant::now();
    let result_bins = solve(&items, bin_width, bin_height, max_bin_len).unwrap();
    println!("Packing time: {:?}", start.elapsed());

    println!("Complete packing. Used bin count: {}", result_bins.len());
    for (i, bin) in result_bins.iter().enumerate() {
        println!("\n=== Atlas {} ===", i + 1);
        for rect in &bin.occupied_rects {
            println!(
                "Request ID: {} -> Coordinate: ({}, {}), Size: {}x{}, Transpose: {}",
                rect.id,
                rect.rect.x,
                rect.rect.y,
                rect.rect.width,
                rect.rect.height,
                rect.transpose,
            );
        }
    }
}

#[test]
fn test_packing_offline() {
    use image_atlas::packing_offline::{RequestRect, solve};

    let mut rng = rand::rngs::Xoshiro256PlusPlus::seed_from_u64(0);
    let items = (0..1024)
        .map(|i| RequestRect {
            id: i,
            width: rng.random_range(1..=16),
            height: rng.random_range(1..=16),
        })
        .collect::<Vec<_>>();

    let bin_width = 64;
    let bin_height = 64;

    let start = std::time::Instant::now();
    let result_bins = solve(&items, bin_width, bin_height).unwrap();
    println!("Packing time: {:?}", start.elapsed());

    println!("Complete packing. Used bin count: {}", result_bins.len());
    for (i, bin) in result_bins.iter().enumerate() {
        println!("\n=== Atlas {} ===", i + 1);
        for rect in &bin.occupied_rects {
            println!(
                "Request ID: {} -> Coordinate: ({}, {}), Size: {}x{}, Transpose: {}",
                rect.id,
                rect.rect.x,
                rect.rect.y,
                rect.rect.width,
                rect.rect.height,
                rect.transpose,
            );
        }
    }
}

#[test]
fn test_packing_online() {
    use image_atlas::packing_online::{RequestRect, solve};

    let mut rng = rand::rngs::Xoshiro256PlusPlus::seed_from_u64(0);
    let items = (0..1024)
        .map(|i| RequestRect {
            id: i,
            width: rng.random_range(1..=16),
            height: rng.random_range(1..=16),
        })
        .collect::<Vec<_>>();

    let bin_width = 64;
    let bin_height = 64;

    let start = std::time::Instant::now();
    let result_bins = solve(&items, bin_width, bin_height).unwrap();
    println!("Packing time: {:?}", start.elapsed());

    println!("Complete packing. Used bin count: {}", result_bins.len());
    for (i, bin) in result_bins.iter().enumerate() {
        println!("\n=== Atlas {} ===", i + 1);
        for rect in &bin.occupied_rects {
            println!(
                "Request ID: {} -> Coordinate: ({}, {}), Size: {}x{}, Transpose: {}",
                rect.id,
                rect.rect.x,
                rect.rect.y,
                rect.rect.width,
                rect.rect.height,
                rect.transpose,
            );
        }
    }
}
