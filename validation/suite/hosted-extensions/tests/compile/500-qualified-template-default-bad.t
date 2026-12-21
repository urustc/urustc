namespace storage { struct Pair {}; }
template<template<class, class> class Entry = storage::Pair> struct Record {};
Record<> data;
