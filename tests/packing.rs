use image_atlas::packing::{RequestRect, solve};

#[test]
fn test_packing() {
    let items = vec![
        RequestRect { id: 1, width: 10, height: 30 },
        RequestRect { id: 2, width: 20, height: 20 },
        RequestRect { id: 3, width: 40, height: 15 },
        RequestRect { id: 4, width: 15, height: 15 },
        RequestRect { id: 5, width: 35, height: 35 },
        RequestRect { id: 6, width: 5,  height: 25 },
    ];

    let bin_width = 50;
    let bin_height = 50;

    let result_bins = solve(&items, bin_width, bin_height).unwrap();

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
        println!("Remaining free rect count: {}", bin.free_rects.len());
    }
}
