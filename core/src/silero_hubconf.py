# Written by Muxo (D70) into torch's hub cache of its own Python. ffsubsync loads silero with
# torch.hub.load("snakers4/silero-vad"); this answers that from the silero-vad package pip
# installed (MIT), so nothing is downloaded or run from GitHub.
#
# ffsubsync asks for one speech probability per 10 ms window (480 samples at its 48 kHz), but
# current silero models take at least 512 samples at 16 kHz (32 ms) at a time and refuse shorter
# input ("Input audio chunk is too short"), so every window failed and counted as silence. The
# adapter collects the windows, runs the model on each full chunk in order, and gives every window
# the probability of the latest full chunk.
dependencies = ["torch"]

import torch
from silero_vad import load_silero_vad
from silero_vad.utils_vad import (
    VADIterator,
    collect_chunks,
    get_speech_timestamps,
    read_audio,
    save_audio,
)


class MuxoChunked:
    """silero's model, taking windows of any length."""

    def __init__(self, model):
        self.model = model
        self.pending = torch.zeros(0)
        self.probability = 0.0

    @staticmethod
    def chunk_size(sampling_rate):
        # 512 samples at 16 kHz; a multiple of 16 kHz is reduced to 16 kHz by silero itself.
        if sampling_rate % 16000 == 0:
            return 512 * (sampling_rate // 16000)
        return 256

    def __call__(self, window, sampling_rate):
        size = self.chunk_size(sampling_rate)
        self.pending = torch.cat([self.pending, window.flatten().float()])
        while self.pending.numel() >= size:
            self.probability = float(self.model(self.pending[:size], sampling_rate))
            self.pending = self.pending[size:]
        return torch.tensor(self.probability)


def silero_vad(onnx=False, force_onnx_cpu=False, opset_version=16):
    model = load_silero_vad(onnx=onnx, opset_version=opset_version)
    utils = (get_speech_timestamps, save_audio, read_audio, VADIterator, collect_chunks)
    return MuxoChunked(model), utils
