# simpleTTS 0.0.1
~~Currently training on [Golos Dataset](https://github.com/salute-developers/golos/blob/master/golos/README_ru.md)!!~~ - Golos is not suitable for  first epoch tts training(it is for sst)


Core concepts:
    - Model trains using online preprocessing(lazy loading)
    - Model will run and train on CPU
    - No vocoder, just Griffin-Lim algo to create wav(NNLS+FGLA+LWS) OR use lightweight vocoder
    - Make alignment with [mfa](https://mfa-models.readthedocs.io/en/latest/acoustic/Russian/Russian%20MFA%20acoustic%20model%20v2_0_0.html#Russian%20MFA%20acoustic%20model%20v2_0_0)
