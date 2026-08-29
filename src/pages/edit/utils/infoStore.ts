import { create } from "zustand";
import { useShallow } from "zustand/shallow";
import { DeepReadonly } from "../../../utils/customUtilityTypes";

export default function createInfoStore<
  Info extends object,
  Mutate extends object,
>() {
  type InfoState = {
    info: Info | null;
    mutate: Mutate | null;
    setState: (nextInfo: Info, nextMutate: Mutate) => void;
    resetState: () => void;
  };

  const useInfoStore = create<InfoState>()((set) => ({
    info: null,
    mutate: null,
    setState: (nextInfo, nextMutate) =>
      set({ info: nextInfo, mutate: nextMutate }),
    resetState: () => set({ info: null, mutate: null }),
  }));

  const updateInfoStore = (nextInfo: Info, nextMutate: Mutate) => {
    useInfoStore.getState().setState(nextInfo, nextMutate);
  };
  const initInfoStore = (nextInfo: Info, nextMutate: Mutate) => {
    const state = useInfoStore.getState();
    // 初期化時に、すでに値がセットされている場合は上書きしない
    if (!state.info || !state.mutate) {
      state.setState(nextInfo, nextMutate);
    }
  };
  const resetInfoStore = () => {
    useInfoStore.getState().resetState();
  };

  // 学習メモ：selectorが返した値が変化しない限り、useInfoStoreのstateが変化しても再レンダリングされない。
  const useEditInfo = <T>(
    selector: (info: Info, mutate: Mutate) => DeepReadonly<T>,
  ): DeepReadonly<T> => {
    return useInfoStore(
      // 配列をそのまま返すと、毎回新しい配列が生成されるため、再レンダリングが発生する。useShallowを使うことで、配列の中身が変化しない限り再レンダリングを防ぐことができる。
      // スタック上にあるアドレスが異なっても、参照先のヒープのデータが同じならば、同じデータであるとみなす関数。
      useShallow((state) => {
        if (state.info && state.mutate) {
          return selector(state.info, state.mutate);
        }
        throw new Error(
          "useEditInfo must be used within a specific component, and it should be setup by initInfoStore before using this hook.",
        );
      }),
    );
  };

  const getInfoStoreState = () => {
    const state = useInfoStore.getState();
    if (state.info && state.mutate) {
      return { info: state.info, mutate: state.mutate };
    }
    return null;
  };
  return {
    initInfoStore,
    updateInfoStore,
    useEditInfo,
    resetInfoStore,
    getInfoStoreState,
  };
}
