use nih_plug::prelude::*;

use gain::MyGain;


fn main() {
    nih_export_standalone::<MyGain>();
}