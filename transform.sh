#!/bin/bash
cargo r --bin=image_processor -- --input input.png --output output_fh.png --plugin mirror --params params_flip_h.json 
cargo r --bin=image_processor -- --input input.png --output output_fv.png --plugin mirror --params params_flip_v.json 
cargo r --bin=image_processor -- --input input.png --output output_fhv.png --plugin mirror --params params_flip_vh.json 
cargo r --bin=image_processor -- --input input.png --output output_b52.png --plugin blur --params params_blur_5x2.json 
