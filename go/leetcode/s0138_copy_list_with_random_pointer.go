//! # 0138. Copy List with Random Pointer
//! 来源: LeetCode | 链接: https://leetcode.com/problems/copy-list-with-random-pointer/description/
//! 难度: Medium ｜ 标签: Hash Table, Linked List
//! 归属: Quest · Hash - Q2 | Date: 2026-12--04

type Node struct {
	Val int
	Next *Node
	Random *Node
}

func copyRandomList(head *Node) *Node {
	// if head == nil {
	// 	return nil
	// }
	//
	// cur := head
	// for cur != nil {
	// 	clone := &Node { Val: cur.Val, Next: cur.Next }
	// 	cur.Next = clone
	// 	cur = clone.Next
	// }
	//
	// cur = head
	// for cur != nil {
	// 	if cur.Random != nil {
	// 		cur.Next.Random = cur.Random.Next;
	// 	}
	// 	cur = cur.Next.Next
	// }
	//
	// cur = head
	// copyHead := head.Next
	// for cur != nil {
	// 	clone := cur.Next
	// 	cur.Next = clone.Next
	// 	if clone.Next != nil {
	// 		clone.Next = clone.Next.Next;
	// 	}
	// 	cur = cur.Next
	// }
	//
	// return copyHead
	
	// hash 版本
	if head == nil {
		return nil
	}

	m := make(map[*Node]*Node)

	cur := head
	for cur !=  nil {
		m[cur] = &Node{Val: cur.Val}
		cur = cur.Next
	}

	cur = head
	for cur != nil {
		m[cur].Next = m[cur.Next]
		m[cur].Random = m[cur.Random]
		cur = cur.Next
	}

	return map[head]

}
