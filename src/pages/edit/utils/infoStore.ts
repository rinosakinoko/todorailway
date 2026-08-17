import { create } from "zustand";

export default function createInfoStore<
  Info extends object,
  Mutate extends object,
>() {
  type InfoState = {
    info: Info | null;
    mutate: Mutate | null;
    setState: (nextInfo: Info, nextMutate: Mutate) => void;
  };

  const useInfoStore = create<InfoState>()((set) => ({
    info: null,
    mutate: null,
    setState: (nextInfo, nextMutate) =>
      set({ info: nextInfo, mutate: nextMutate }),
  }));

  const setInfoStore = (nextInfo: Info, nextMutate: Mutate) => {
    useInfoStore.getState().setState(nextInfo, nextMutate);
  };

  // 学習メモ：selectorが返した値が変化しない限り、useInfoStoreのstateが変化しても再レンダリングされない。
  const useEditInfo = <T>(
    selector: (info: Info, mutate: Mutate) => Readonly<T>,
  ): Readonly<T> => {
    return useInfoStore((state) => {
      if (state.info && state.mutate) {
        return selector(state.info, state.mutate);
      }
      throw new Error(
        "useEditInfo must be used within a specific component, and it should be setup by setInfoStore before using this hook.",
      );
    });
  };
  return { setInfoStore, useEditInfo };
}
