pub fn linear_period(note: u8, finetune: i8) -> f32 {
    10.0 * 12.0 * 16.0 * 4.0 - note as f32 * 16.0 * 4.0 - finetune as f32 / 2.0
}

pub fn linear_freq(note: u8, finetune: i8) -> f32 {
    f32::powf(
        2.0,
        (6.0 * 12.0 * 16.0 * 4.0 - linear_period(note, finetune)) / (12.0 * 16.0 * 4.0),
    ) * 8363.0
}

const AMIGA_PERIOD_TABLE: [u16; 96] = [
    907, 900, 894, 887, 881, 875, 868, 862, 856, 850, 844, 838, 832, 826, 820, 814, 808, 802, 796,
    791, 785, 779, 774, 768, 762, 757, 752, 746, 741, 736, 730, 725, 720, 715, 709, 704, 699, 694,
    689, 684, 678, 675, 670, 665, 660, 655, 651, 646, 640, 636, 632, 628, 623, 619, 614, 610, 604,
    601, 597, 592, 588, 584, 580, 575, 570, 567, 563, 559, 555, 551, 547, 543, 538, 535, 532, 528,
    524, 520, 516, 513, 508, 505, 502, 498, 494, 491, 487, 484, 480, 477, 474, 470, 467, 463, 460,
    457,
];

pub fn amiga_period(note: u8, finetune: i8) -> f32 {
    let pos = ((note % 12) * 8).strict_add_signed(finetune / 16) as usize;
    let frac = (finetune as f32 / 16.0).fract();

    let lower = AMIGA_PERIOD_TABLE[pos] as f32;
    let upper = AMIGA_PERIOD_TABLE[pos] as f32;
    (lower * (1.0 - frac) + upper * frac) * 16.0 / 2.0f32.powf(note as f32 / 12.0)
}

pub fn amiga_freq(note: u8, finetune: i8) -> f32 {
    8363.0 * 1712.0 / amiga_period(note, finetune)
}
