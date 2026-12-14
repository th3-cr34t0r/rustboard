use crate::config::{
    COL_CNT, ENTER_SLEEP_DEBOUNCE, KEY_DEBOUNCE, MATRIX_KEYS_BUFFER, P_IN_CNT, P_OUT_CNT, ROW_CNT,
};
use crate::keycodes::KC;
use crate::{MATRIX_KEYS_LOCAL, delay_ms, delay_us};

#[cfg(feature = "defmt")]
use defmt::{Format, info};
use embassy_futures::select::{Either, select, select_array};
use embassy_nrf::Peri;
use embassy_nrf::gpio::{AnyPin, Input, Level, Output, OutputDrive, Pull};
use embassy_time::Instant;

#[cfg_attr(feature = "defmt", derive(Format))]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KeyPos {
    pub row: u8,
    pub col: u8,
}

impl KeyPos {
    pub fn default() -> Self {
        Self { row: 255, col: 255 }
    }
}

#[cfg_attr(feature = "defmt", derive(Format))]
#[derive(Default, PartialEq, Debug, Clone, Copy)]
pub enum KeyState {
    #[default]
    Released,
    Pressed,
}

#[cfg_attr(feature = "defmt", derive(Format))]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Key {
    pub code: KC,
    pub position: KeyPos,
    pub state: KeyState,
    pub time: Instant,
}

impl Default for Key {
    fn default() -> Self {
        Self {
            code: KC::default(),
            position: KeyPos::default(),
            state: KeyState::default(),
            time: Instant::now(),
        }
    }
}

#[cfg_attr(feature = "defmt", derive(Format))]
#[derive(Copy, Clone, PartialEq)]
struct MatrixKey {
    keypos: KeyPos,
    time: Instant,
}

impl Default for MatrixKey {
    fn default() -> Self {
        Self {
            keypos: KeyPos::default(),
            time: Instant::now(),
        }
    }
}

pub struct Matrix<'a> {
    p_out_arr: [Output<'a>; P_OUT_CNT],
    p_in_arr: [Input<'a>; P_IN_CNT],
    keys: [MatrixKey; MATRIX_KEYS_BUFFER],
    keys_to_send_new: [KeyPos; MATRIX_KEYS_BUFFER],
    keys_to_send_old: [KeyPos; MATRIX_KEYS_BUFFER],
}

impl<'a> Matrix<'a> {
    pub fn init(
        p_row_arr: [Peri<'a, AnyPin>; ROW_CNT],
        p_col_arr: [Peri<'a, AnyPin>; COL_CNT],
    ) -> Self {
        //
        #[cfg(all(not(feature = "col2row"), not(feature = "pcb_edition")))]
        let p_out_arr =
            p_row_arr.map(|p_row| Output::new(p_row, Level::Low, OutputDrive::Standard));
        #[cfg(all(not(feature = "col2row"), not(feature = "pcb_edition")))]
        let p_in_arr = p_col_arr.map(|p_col| Input::new(p_col, Pull::Down));

        //
        #[cfg(all(feature = "col2row", not(feature = "pcb_edition")))]
        let p_out_arr =
            p_col_arr.map(|p_col| Output::new(p_col, Level::Low, OutputDrive::Standard));
        #[cfg(all(feature = "col2row", not(feature = "pcb_edition")))]
        let p_in_arr = p_row_arr.map(|p_row| Input::new(p_row, Pull::Down));

        //
        #[cfg(all(feature = "col2row", feature = "pcb_edition", feature = "peripheral"))]
        let p_out_arr =
            p_col_arr.map(|p_col| Output::new(p_col, Level::Low, OutputDrive::Standard));
        #[cfg(all(feature = "col2row", feature = "pcb_edition", feature = "peripheral"))]
        let p_in_arr = p_row_arr.map(|p_row| Input::new(p_row, Pull::Down));

        //
        #[cfg(all(feature = "col2row", feature = "pcb_edition", feature = "central"))]
        let p_out_arr = {
            let mut cols = p_col_arr;
            cols.reverse();
            cols.map(|p_col| Output::new(p_col, Level::Low, OutputDrive::Standard))
        };

        #[cfg(all(feature = "col2row", feature = "pcb_edition", feature = "central"))]
        let p_in_arr = p_row_arr.map(|p_row| Input::new(p_row, Pull::Down));

        Self {
            p_out_arr,
            p_in_arr,
            keys: [MatrixKey::default(); MATRIX_KEYS_BUFFER],
            keys_to_send_new: [KeyPos::default(); MATRIX_KEYS_BUFFER],
            keys_to_send_old: [KeyPos::default(); MATRIX_KEYS_BUFFER],
        }
    }

    /// Debounce the registered keys
    async fn debouncer(&mut self) {
        let instant = Instant::now();

        for c_key in self
            .keys
            .iter_mut()
            .filter(|c_key| c_key.keypos != KeyPos::default())
        {
            if instant >= c_key.time + KEY_DEBOUNCE {
                #[cfg(feature = "defmt")]
                info!("[debounce] debounced key: {:?}", c_key.keypos);
                c_key.keypos = KeyPos::default();
            }
        }
    }

    async fn enter_async_interrupt(&mut self) {
        if self.keys.iter().all(|key| key.keypos == KeyPos::default()) {
            for p_out in self.p_out_arr.iter_mut() {
                p_out.set_high();
                // delay so port propagates
                delay_us(10).await;
            }

            let futs = self.p_in_arr.each_mut().map(|p_in| p_in.wait_for_high());

            match select(select_array(futs), delay_ms(ENTER_SLEEP_DEBOUNCE)).await {
                Either::First(_) => {
                    // key has been pressed, but first set all p_out to low
                    for p_out in self.p_out_arr.iter_mut() {
                        p_out.set_low();
                        // delay so port propagates
                        delay_us(10).await;
                    }
                }
                Either::Second(()) => {
                    // enter sleep
                    // TODO:
                }
            }
        }
    }

    /// Main function for scanning and registering keys
    pub async fn scan(&mut self) {
        let matrix_keys_sender = MATRIX_KEYS_LOCAL
            .publisher()
            .expect("Failed to create publisher");

        loop {
            // run matrix scan
            for (p_out_cnt, p_out) in self.p_out_arr.iter_mut().enumerate() {
                p_out.set_high();
                // delay so port propagates
                delay_us(10).await;

                // get the pressed keys
                for (p_in_cnt, p_in) in self.p_in_arr.iter().enumerate() {
                    if p_in.is_high() {
                        let new_m_key = MatrixKey {
                            #[cfg(not(feature = "col2row"))]
                            keypos: KeyPos {
                                row: p_out_cnt as u8,
                                col: p_in_cnt as u8,
                            },

                            #[cfg(feature = "col2row")]
                            keypos: KeyPos {
                                row: p_in_cnt as u8,
                                col: p_out_cnt as u8,
                            },

                            time: Instant::now(),
                        };

                        // add the new key position only if it is not contained
                        if !self
                            .keys
                            .iter()
                            .any(|c_key| c_key.keypos == new_m_key.keypos)
                        {
                            // add it to a free slot
                            if let Some(index) = self
                                .keys
                                .iter()
                                .position(|&key_pos| key_pos.keypos == KeyPos::default())
                            {
                                self.keys[index] = new_m_key;
                            };
                        }
                        // update its time
                        else if let Some(index) = self
                            .keys
                            .iter()
                            .position(|c_key| c_key.keypos == new_m_key.keypos)
                        {
                            self.keys[index].time = Instant::now();
                        }
                    }
                }

                // set p_out to low
                p_out.set_low();

                // we aim at 1ms scan interval
                delay_us(1000 / P_OUT_CNT as u64).await;
            }

            // debouncer
            self.debouncer().await;

            // Copy the keys that should be sent to key_provision
            for (index, c_key) in self.keys.iter().enumerate() {
                self.keys_to_send_new[index] = c_key.keypos;
            }

            // send the new keys
            if self.keys_to_send_new != self.keys_to_send_old {
                #[cfg(feature = "defmt")]
                info!("[matrix] sent keys: {:?}", self.keys_to_send_new);

                // send the keys
                matrix_keys_sender.publish(self.keys_to_send_new).await;

                self.keys_to_send_old = self.keys_to_send_new;
            }

            self.enter_async_interrupt().await;
        }
    }
}
