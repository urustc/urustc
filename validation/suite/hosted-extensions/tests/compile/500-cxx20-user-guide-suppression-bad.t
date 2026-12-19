template <class T> struct Bucket {
    T data;
};
template <class T> Bucket(T *) -> Bucket<T *>;
Bucket invalid{1};
