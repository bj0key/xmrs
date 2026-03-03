use xmparse::{Xm, instrument::Instrument, sample::SampleData};

pub struct SampleCache {
    /// The concatenated data of all samples.
    data: Vec<f32>,
    /// Indices into `data`, to where every sample starts.
    /// Sample `i` is stored at `data[samples[i]..samples[i+1]]`, unless it's the last sample,
    /// in which case it's stored at `data[samples[i]..]`
    samps: Vec<usize>,
    /// Indices into `samples` to where each instrument's samples begin.
    /// Overall, sample `s` of instrument `i` begins at `data[inst_idxs[i] + s]`
    insts: Vec<usize>,
}

impl SampleCache {
    fn from_insts(insts: &[Instrument]) -> Self {
        let data_size = insts
            .iter()
            .flat_map(|i| i.samples.iter().map(|s| s.data.len()))
            .sum();
        let sample_count = insts.iter().map(|i| i.samples.len()).sum();
        let inst_count = insts.len();

        let mut data = Vec::with_capacity(data_size);
        let mut samples = Vec::with_capacity(sample_count);
        let mut insts_idxs = Vec::with_capacity(inst_count);

        for i in insts {
            insts_idxs.push(samples.len());

            for s in &i.samples {
                samples.push(data.len());

                match &s.data {
                    SampleData::I8s(items) => {
                        data.extend(items.iter().map(|i| *i as f32 / 128.0));
                    }
                    SampleData::I16s(items) => {
                        data.extend(items.iter().map(|i| *i as f32 / 32768.0));
                    }
                }
            }
        }

        Self {
            data,
            samps: samples,
            insts: insts_idxs,
        }
    }

    pub fn from_xm(xm: &Xm) -> Self {
        Self::from_insts(&xm.insts)
    }

    /// Returns the total number of samples belonging to a given instrument number.
    /// If the instrument number is invalid, returns None.
    fn sample_count(&self, instrument: usize) -> Option<usize> {
        let inst = *self.insts.get(instrument)?;
        if instrument == self.insts.len() - 1 {
            // Last instrument
            Some(self.samps.len() - inst)
        } else {
            // Not the last instrument
            let next = *self.insts.get(instrument + 1)?;
            Some(next - inst)
        }
    }

    /// Gets the starting index for a given instrument and sample.
    /// Returns `None` if the instrument-sample combo is invalid (i.e. either are out-of-bounds)
    fn start_index(&self, instrument: usize, sample: usize) -> Option<usize> {
        if self.sample_count(instrument)? < sample {
            return None;
        }
        let offset = *self.insts.get(instrument)?;
        self.samps.get(offset + sample).copied()
    }

    /// Gets the ending index for a given instrument and sample.
    /// Returns `None` is the instrument-sample combo is invalid (i.e either are out-of-bounds)
    fn end_index(&self, instrument: usize, sample: usize) -> Option<usize> {
        if self.sample_count(instrument)? < sample {
            return None;
        }
        let offset = *self.insts.get(instrument)?;
        if offset + sample == self.samps.len() {
            // this is the last sample of the last instrument, end idx is straight-up
            // the end of the data
            Some(self.data.len() + 1)
        } else {
            // end idx is the start idx of the next sample
            self.samps.get(offset + sample + 1).copied()
        }
    }

    /// Given both an instrument and sample ID, returns the slice of data containing
    /// that given sample's data. Returns `None` if the instrument ID is out of bounds,
    /// or the sample ID is out of bounds for the given instrument
    pub fn get(&self, instrument: usize, sample: usize) -> Option<&[f32]> {
        let start = self.start_index(instrument, sample)?;
        let end = self.end_index(instrument, sample)?;
        self.data.get(start..end)
    }
}
