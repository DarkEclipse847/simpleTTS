# simpleTTS 0.0.1
~~Currently training on [Golos Dataset](https://github.com/salute-developers/golos/blob/master/golos/README_ru.md)!!~~ - Golos is not suitable for  first epoch tts training(it is for sst)


Core concepts:
    - Model trains using online preprocessing(lazy loading)
    - Model will run and train on CPU
    - No vocoder, just Griffin-Lim algo to create wav(NNLS+FGLA+LWS) OR use lightweight vocoder
