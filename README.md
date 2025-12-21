# Rust Data Structures & Algorithms (DSA)

A curated collection of **Data Structures and Algorithms implemented in Rust**, focused on **clarity, correctness, and performance**.

This repository is intended for:
- Learning Rust through practical problem solving
- Understanding classic DSA concepts
- Preparing for coding interviews
- Practicing idiomatic and safe Rust


## Problems

### Blind 75

#### Array & Hashing

- [x] Contains Duplicate
      [[#217]](https://leetcode.com/problems/contains-duplicate/)
      [src/array_hashing/contains_duplicate.rs](src/array_hashing/contains_duplicate.rs)
- [x] Valid Anagram
      [[#242]](https://leetcode.com/problems/valid-anagram/)
      [src/array_hashing/is_anagram.rs](src/array_hashing/is_anagram.rs)
- [x] Two Sum
      [[#1]](https://leetcode.com/problems/two-sum/)
      [src/array_hashing/two_sum.rs](src/array_hashing/two_sum.rs)
- [x] Group Anagrams
      [[#49]](https://leetcode.com/problems/group-anagrams/)
      [src/array_hashing/group_anagrams.rs](src/array_hashing/group_anagrams.rs)
- [ ] Top K Frequent Elements
      [[#347]](https://leetcode.com/problems/top-k-frequent-elements/)
- [ ] Encode and Decode Strings
      [[#271]](https://leetcode.com/problems/encode-and-decode-strings/)
- [ ] Product of Array Except Self
      [[#238]](https://leetcode.com/problems/product-of-array-except-self/)
- [ ] Longest Consecutive Sequence
      [[#128]](https://leetcode.com/problems/longest-consecutive-sequence/)

#### Two Pointers

- [x] Valid Palindrome
      [[#125]](https://leetcode.com/problems/valid-palindrome/)
      src/two_pointers/is_palindrome.rs
- [x] 3 Sum
      [[#15]](https://leetcode.com/problems/3sum/)
      src/two_pointers/three_sum.rs
- [x] Container With Most Water
      [[#11]](https://leetcode.com/problems/container-with-most-water/)
      src/two_pointers/max_area.rs

#### Sliding Window

- [x] Best Time to Buy and Sell Stock
      [[#121]](https://leetcode.com/problems/best-time-to-buy-and-sell-stock/)
      src/sliding_window/max_profit.rs
- [x] Longest Substring Without Repeating Characters 
      [[#3]](https://leetcode.com/problems/longest-substring-without-repeating-characters/)
      src/sliding_window/length_of_longest_substring.rs
- [x] Longest Repeating Character Replacement
      [[#424]](https://leetcode.com/problems/longest-repeating-character-replacement/)
      src/sliding_window/character_replacement.rs
- [x] Minimum Window Substring
      [[#76]](https://leetcode.com/problems/minimum-window-substring/)
      src/sliding_window/min_window.rs
      

#### Stack

- [x] Valid Parentheses
      [[#20]](https://leetcode.com/problems/valid-parentheses/)
      src/stack/is_valid_parentheses.rs
      
#### Binary Search

- [x] Find Minimum In Rotated Sorted Array
      [[#153]](https://leetcode.com/problems/find-minimum-in-rotated-sorted-array/)
      src/binary_search/find_min.rs
- [x] Search In Rotated Sorted Array
      [[#33]](https://leetcode.com/problems/search-in-rotated-sorted-array/)
      src/binary_search/search.rs

#### Linked List 

- [x] Reverse Linked List
      [[#206]](https://leetcode.com/problems/reverse-linked-list/) 
      src/linked_list/reverse_list.rs
- [x] Merge Two Sorted Lists 
      [[#21]](https://leetcode.com/problems/merge-two-sorted-lists/)
      src/linked_list/merge_two_lists.rs
- [x] Linked List Cycle
      [[#141]](https://leetcode.com/problems/linked-list-cycle/)
      src/linked_list/has_cycle.rs
- [x] Reorder List
      [[#143]](https://leetcode.com/problems/reorder-list/)
      src/linked_list/reorder_list.rs
- [x] Remove Nth Node From End of List
      [[#19]](https://leetcode.com/problems/remove-nth-node-from-end-of-list/)
      src/linked_list/remove_nth_from_end.rs
- [x] Merge K Sorted Lists
      [[#23]](https://leetcode.com/problems/merge-k-sorted-lists/)
      src/linked_list/merge_k_lists.rs

#### Trees

- [x] Invert Binary Tree
      [[#226]](https://leetcode.com/problems/invert-binary-tree/)
      src/trees/invert_tree.rs
- [x] Maximum Depth of Binary Tree
      [[#104]](https://leetcode.com/problems/maximum-depth-of-binary-tree/)
      src/trees/max_depth.rs
- [x] Same Tree
      [[#100]](https://leetcode.com/problems/same-tree/)
      src/trees/is_same_tree.rs
- [ ] Subtree of Another Tree
      [[#572]](https://leetcode.com/problems/subtree-of-another-tree/)
- [ ] Lowest Common Ancestor of a Binary Search Tree
      [[#235]](https://leetcode.com/problems/lowest-common-ancestor-of-a-binary-search-tree/)
- [ ] Binary Tree Level Order Traversal
      [[#102]](https://leetcode.com/problems/binary-tree-level-order-traversal/)
- [ ] Validate Binary Search Tree
      [[#98]](https://leetcode.com/problems/validate-binary-search-tree/)
- [ ] Kth Smallest Element In a Bst
      [[#230]](https://leetcode.com/problems/kth-smallest-element-in-a-bst/)
- [ ] Construct Binary Tree From Preorder And Inorder Traversal
      [[#105]](https://leetcode.com/problems/construct-binary-tree-from-preorder-and-inorder-traversal/)
- [ ] Binary Tree Maximum Path Sum
      [[#124]](https://leetcode.com/problems/binary-tree-maximum-path-sum/)
- [ ] Serialize And Deserialize Binary Tree
      [[#297]](https://leetcode.com/problems/serialize-and-deserialize-binary-tree/)

#### Heap / Priority Queue

- [ ] Find Median From Data Stream
      [[#295]](https://leetcode.com/problems/find-median-from-data-stream/)

#### Backtracking

- [ ] Combination Sum
      [[#39]](https://leetcode.com/problems/combination-sum/)
- [ ] Word Search
      [[#79]](https://leetcode.com/problems/word-search/)

#### Tries

- [ ] Implement Trie Prefix Tree
      [[#208]](https://leetcode.com/problems/implement-trie-prefix-tree/)
- [ ] Design Add And Search Words Data Structure
      [[#211]](https://leetcode.com/problems/design-add-and-search-words-data-structure/)
- [ ] Word Search II
      [[#212]](https://leetcode.com/problems/word-search-ii/)

#### Graphs

- [ ] Number of Islands
      [[#200]](https://leetcode.com/problems/number-of-islands/)
- [ ] Clone Graph
      [[#133]](https://leetcode.com/problems/clone-graph/)
- [ ] Pacific Atlantic Water Flow
      [[#417]](https://leetcode.com/problems/pacific-atlantic-water-flow/)
- [ ] Course Schedule
      [[#207]](https://leetcode.com/problems/course-schedule/)
- [ ] Graph Valid Tree
      [[#261]](https://leetcode.com/problems/graph-valid-tree/)
- [ ] Number of Connected Components In An Undirected Graph
      [[#323]](https://leetcode.com/problems/number-of-connected-components-in-an-undirected-graph/)

#### Advanced Graphs

- [ ] Alien Dictionary
      [[#269]](https://leetcode.com/problems/alien-dictionary/)

#### 1-D Dynamic Programming

- [ ] Climbing Stairs
      [[#70]](https://leetcode.com/problems/climbing-stairs/)
- [ ] House Robber
      [[#198]](https://leetcode.com/problems/house-robber/)
- [ ] House Robber II
      [[#213]](https://leetcode.com/problems/house-robber-ii/)
- [ ] Longest Palindromic Substring
      [[#5]](https://leetcode.com/problems/longest-palindromic-substring/)
- [ ] Palindromic Substrings
      [[#647]](https://leetcode.com/problems/palindromic-substrings/)
- [ ] Decode Ways
      [[#91]](https://leetcode.com/problems/decode-ways/)
- [ ] Coin Change
      [[#322]](https://leetcode.com/problems/coin-change/)
- [ ] Maximum Product Subarray
      [[#152]](https://leetcode.com/problems/maximum-product-subarray/)
- [ ] Word Break
      [[#139]](https://leetcode.com/problems/word-break/)
- [ ] Longest Increasing Subsequence
      [[#300]](https://leetcode.com/problems/longest-increasing-subsequence/)

#### 2-D Dynamic Programming

- [ ] Unique Paths
      [[#62]](https://leetcode.com/problems/unique-paths/)
- [ ] Longest Common Subsequence
      [[#1143]](https://leetcode.com/problems/longest-common-subsequence/)

#### Greedy

- [ ] Maximum Subarray
      [[#53]](https://leetcode.com/problems/maximum-subarray/)
- [ ] Jump Game
      [[#55]](https://leetcode.com/problems/jump-game/)

#### Intervals

- [ ] Insert Interval
      [[#57]](https://leetcode.com/problems/insert-interval/)
- [ ] Merge Intervals
      [[#56]](https://leetcode.com/problems/merge-intervals/)
- [ ] Non Overlapping Intervals
      [[#435]](https://leetcode.com/problems/non-overlapping-intervals/)
- [ ] Meeting Rooms
      [[#252]](https://leetcode.com/problems/meeting-rooms/)
- [ ] Meeting Rooms II
      [[#253]](https://leetcode.com/problems/meeting-rooms-ii/)

#### Math & Geometry

- [ ] Rotate Image
      [[#48]](https://leetcode.com/problems/rotate-image/)
- [ ] Spiral Matrix
      [[#54]](https://leetcode.com/problems/spiral-matrix/)
- [ ] Set Matrix Zeroes
      [[#73]](https://leetcode.com/problems/set-matrix-zeroes/)

#### Bit Manipulation

- [ ] Number of 1 Bits
      [[#191]](https://leetcode.com/problems/number-of-1-bits/)
- [ ] Counting Bits
      [[#338]](https://leetcode.com/problems/counting-bits/)
- [ ] Reverse Bits
      [[#190]](https://leetcode.com/problems/reverse-bits/)
- [ ] Missing Number
      [[#268]](https://leetcode.com/problems/missing-number/)
- [ ] Sum of Two Integers
      [[#371]](https://leetcode.com/problems/sum-of-two-integers/)
